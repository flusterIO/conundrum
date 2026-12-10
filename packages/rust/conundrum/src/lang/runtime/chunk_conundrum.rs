//! Splits a note into chunks for AI context and the vector store.
//!
//! The note is rendered to Markdown first (Logic blocks evaluated, components rendered, math kept
//! as `$…$` LaTeX), because that's the text a model should see, not raw component syntax. The
//! Markdown is then split by `text-splitter`'s Markdown splitter, which prefers the largest units
//! that fit: sections under headings, then paragraphs, then sentences. It parses with math enabled,
//! so `$…$` and `$$…$$` aren't cut unless one alone is bigger than a chunk.
//!
//! Each chunk records the headings it sits under, so a search hit can say where in the note it
//! came from.

use serde::{Deserialize, Serialize};
use text_splitter::{ChunkConfig, MarkdownSplitter};

use crate::lang::runtime::{
    chunk_config::ChunkConundrumOptions,
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::{conundrum_error_variant::ConundrumResult, parse_state::ConundrumCompileTarget},
};

/// One piece of a note.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ConundrumChunk {
    /// Zero-based position of the chunk in the note.
    pub index: u32,
    /// The chunk's text: part of the note rendered to Markdown.
    pub content: String,
    /// The headings the chunk is under, outermost first, e.g. `["Methods", "Setup"]`.
    pub heading_path: Vec<String>,
    /// Byte offset of the chunk in the rendered Markdown (not in the source note).
    pub offset: u32,
}

/// Renders `content` (a Conundrum note) to Markdown and splits it into chunks.
pub fn chunk_conundrum(content: &str,
                       note_id: Option<String>,
                       options: &ChunkConundrumOptions)
                       -> ConundrumResult<Vec<ConundrumChunk>> {
    let mut parse_options = ParseConundrumOptions::for_chunking();
    parse_options.content = content.to_string();
    parse_options.note_id = note_id;
    parse_options.target = ConundrumCompileTarget::Markdown;
    let rendered = run_conundrum(parse_options)?;
    Ok(chunk_markdown(&rendered.content, options))
}

/// Splits Markdown into chunks (see the module docs).
pub fn chunk_markdown(markdown: &str, options: &ChunkConundrumOptions) -> Vec<ConundrumChunk> {
    let max = (options.max_chunk_size as usize).max(1);
    let overlap = (options.overlap as usize).min(max - 1);
    let config = ChunkConfig::new(max).with_overlap(overlap).unwrap_or_else(|_| ChunkConfig::new(max));
    let splitter = MarkdownSplitter::new(config);
    let headings = headings(markdown);

    splitter.chunk_indices(markdown)
            .enumerate()
            .map(|(index, (offset, text))| ConundrumChunk { index: index as u32,
                                                            content: text.to_string(),
                                                            heading_path: heading_path_at(&headings, offset),
                                                            offset: offset as u32 })
            .collect()
}

/// An ATX heading in the rendered Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Heading {
    offset: usize,
    depth: usize,
    title: String,
}

/// The ATX headings (`## Title`) in `markdown`, skipping `#` lines inside fenced code and `$$`
/// math blocks.
fn headings(markdown: &str) -> Vec<Heading> {
    let mut found = Vec::new();
    let mut fence: Option<&str> = None;
    let mut in_math = false;
    let mut offset = 0;
    for line in markdown.split_inclusive('\n') {
        let line_offset = offset;
        offset += line.len();
        let trimmed = line.trim();

        if let Some(marker) = fence {
            if trimmed.starts_with(marker) {
                fence = None;
            }
            continue;
        }
        if in_math {
            if trimmed.ends_with("$$") {
                in_math = false;
            }
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(&trimmed[..3]);
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("$$") {
            in_math = !rest.contains("$$");
            continue;
        }

        let depth = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&depth) {
            let rest = &trimmed[depth..];
            if rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t') {
                found.push(Heading { offset: line_offset,
                                     depth,
                                     title: heading_title(rest) });
            }
        }
    }
    found
}

/// A heading's text without a trailing `{#id}` or closing `#`s.
fn heading_title(rest: &str) -> String {
    let mut title = rest.trim();
    if title.ends_with('}') {
        if let Some(start) = title.rfind("{#") {
            title = title[..start].trim_end();
        }
    }
    title.trim_end_matches('#').trim_end().to_string()
}

/// The titles of the headings enclosing `offset`, outermost first. A chunk that starts with a
/// heading is under that heading.
fn heading_path_at(headings: &[Heading], offset: usize) -> Vec<String> {
    let mut stack: Vec<&Heading> = Vec::new();
    for heading in headings.iter().take_while(|h| h.offset <= offset) {
        while stack.last().is_some_and(|top| top.depth >= heading.depth) {
            stack.pop();
        }
        stack.push(heading);
    }
    stack.into_iter().map(|h| h.title.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(max: u32) -> ChunkConundrumOptions {
        ChunkConundrumOptions { max_chunk_size: max,
                                overlap: 0 }
    }

    #[test]
    fn short_text_is_one_chunk() {
        let chunks = chunk_markdown("# Title\n\nSome text.", &options(500));
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].heading_path, ["Title"]);
        assert_eq!(chunks[0].index, 0);
    }

    #[test]
    fn chunks_respect_the_size_limit() {
        let markdown = format!("# A\n\n{}", "A sentence that goes on for a while. ".repeat(40));
        let chunks = chunk_markdown(&markdown, &options(120));
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            assert!(chunk.content.chars().count() <= 120, "{chunk:?}");
        }
    }

    #[test]
    fn records_the_heading_path() {
        let markdown = "# Methods\n\nIntro text here.\n\n## Setup\n\nThe setup paragraph.\n\n## Results\n\nResult text.\n";
        let chunks = chunk_markdown(markdown, &options(30));
        let path_of = |needle: &str| chunks.iter().find(|c| c.content.contains(needle)).unwrap().heading_path.clone();
        assert_eq!(path_of("Intro"), ["Methods"]);
        assert_eq!(path_of("setup paragraph"), ["Methods", "Setup"]);
        assert_eq!(path_of("Result text"), ["Methods", "Results"]);
    }

    #[test]
    fn keeps_display_math_whole() {
        let math = "$$\n\\int_0^1 x^2 \\, dx = \\frac{1}{3}\n$$";
        let markdown = format!("# Calc\n\n{}\n\n{}\n\n{}\n", "Words before. ".repeat(6), math, "Words after. ".repeat(6));
        let chunks = chunk_markdown(&markdown, &options(60));
        assert!(chunks.iter().any(|c| c.content.contains(math)), "{chunks:#?}");
    }

    #[test]
    fn ignores_hashes_in_code_and_math() {
        let markdown = "# Real\n\n```python\n# not a heading\n```\n\n$$\n# also not\n$$\n\n## Sub {#sub-id}\n";
        let titles: Vec<String> = headings(markdown).into_iter().map(|h| h.title).collect();
        assert_eq!(titles, ["Real", "Sub"]);
    }

    #[test]
    fn overlap_is_clamped() {
        let chunks = chunk_markdown(&"word ".repeat(100), &ChunkConundrumOptions { max_chunk_size: 40,
                                                                                 overlap: 1000 });
        assert!(chunks.len() > 1);
    }

    #[test]
    fn chunks_a_rendered_note() {
        let note = "# Title\n\nSome text with $x^2$ math.\n\n## Part\n\nMore text.\n";
        let chunks = chunk_conundrum(note, None, &ChunkConundrumOptions::default()).unwrap();
        assert!(!chunks.is_empty());
        assert!(chunks.iter().any(|c| c.content.contains("Some text")), "{chunks:#?}");
        assert_eq!(chunks[0].heading_path.first().map(String::as_str), Some("Title"), "{chunks:#?}");
    }
}
