//! # In-content documentation
//!
//! The docs shown by `Name?` (short) and `Name??` (full) in a note, for topics that aren't a
//! component: Markdown, math, Conundrum itself, ….
//!
//! Each topic is written once, as `templates/docs/embedded/in_content/<name>.cdrm` in this crate,
//! and [`write_in_content_docs`] writes it to Conundrum's embedded docs as
//! `packages/rust/conundrum/src/embedded/in_content_docs/<name>-full.mdx` and
//! `<name>-short.mdx`, where `InContentDocumentationId::to_embedded_file_name` finds them:
//!
//! - **Short** (`?`): every ```` ```long-docs ```` block removed.
//! - **Full** (`??`): every `long-docs` block unwrapped, its content kept in place.
//!
//! Other code blocks are left alone, `long-docs` blocks inside them included, so a doc can show
//! the syntax in an example. Use more backticks for the outer block, as usual.
//!
//! `<<DOCUMENTATION_CONSTANT:path>>` is replaced with the content of `path`, relative to the
//! Conundrum repository root, for generated content like the component list.
//!
//! These sources aren't askama templates: `scripts/gather_generators.ts` skips this directory, so
//! examples can use `{#id}`, `{{ }}` and the like freely.
//!
//! A new topic also needs an `InContentDocumentationId` variant mapped to its file name. These
//! files take priority over Fluster's `docs/in_content_docs`: the `docgen:inContent` task runs
//! after `docgen:copyDocumentationToRust`, so a file here overwrites the one Fluster wrote.

use std::path::{Path, PathBuf};

use crate::{
    errors::{DocGenError, DocGenResult},
    workspace_utils::get_workspace_root_duplicate::get_workspace_root,
};

/// The source files, relative to the Conundrum repository root.
pub const IN_CONTENT_SOURCE_DIR: &str = "packages/rust/conundrum_docgen/templates/docs/embedded/in_content";
/// Where they're written, relative to the Conundrum repository root.
pub const IN_CONTENT_OUTPUT_DIR: &str = "packages/rust/conundrum/src/embedded/in_content_docs";

/// The label of a code block that only appears in the full docs.
const LONG_DOCS_LABEL: &str = "long-docs";

/// A topic's two formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentationPair {
    pub short: String,
    pub full: String,
}

/// Splits a doc into its short and full formats by its `long-docs` blocks.
pub fn documentation_pair(content: &str) -> DocumentationPair {
    let mut short = String::with_capacity(content.len());
    let mut full = String::with_capacity(content.len());
    let lines: Vec<&str> = content.split_inclusive('\n').collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let Some((fence, label)) = opening_fence(line) else {
            short.push_str(line);
            full.push_str(line);
            i += 1;
            continue;
        };
        // The block runs to the next line that's the same fence, or to the end of the doc.
        let close = (i + 1..lines.len()).find(|&j| lines[j].trim_end() == fence);
        let end = close.unwrap_or(lines.len() - 1);
        if label == LONG_DOCS_LABEL && close.is_some() {
            // Short: dropped. Full: its content, without the fences.
            for inner in &lines[i + 1..end] {
                full.push_str(inner);
            }
            // Keep the doc ending in a newline if the closing fence did.
            if lines[end].ends_with('\n') && !full.ends_with('\n') {
                full.push('\n');
            }
        } else {
            for block_line in &lines[i..=end] {
                short.push_str(block_line);
                full.push_str(block_line);
            }
        }
        i = end + 1;
    }
    DocumentationPair { short: collapse_blank_lines(&short),
                        full: collapse_blank_lines(&full) }
}

/// The fence (three or more backticks) and label of a line that opens a code block.
fn opening_fence(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_end_matches(['\n', '\r']);
    let ticks = line.len() - line.trim_start_matches('`').len();
    if ticks < 3 {
        return None;
    }
    Some((&line[..ticks], line[ticks..].trim()))
}

/// Removing a block can leave a run of blank lines: keep at most one.
fn collapse_blank_lines(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut blank_run = 0;
    let mut in_code = None::<String>;
    for line in s.split_inclusive('\n') {
        // Blank lines inside code blocks are content.
        if let Some(fence) = &in_code {
            if line.trim_end() == fence {
                in_code = None;
            }
            out.push_str(line);
            continue;
        }
        if let Some((fence, _)) = opening_fence(line) {
            in_code = Some(fence.to_string());
        }
        if line.trim().is_empty() {
            blank_run += 1;
            if blank_run > 1 {
                continue;
            }
        } else {
            blank_run = 0;
        }
        out.push_str(line);
    }
    // And end with exactly one newline.
    let trimmed = out.trim_end();
    if trimmed.is_empty() { String::new() } else { format!("{}\n", trimmed) }
}

/// Replaces each `<<DOCUMENTATION_CONSTANT:path>>` with the file at `path` under `root`.
pub fn replace_documentation_constants(content: &str, root: &Path) -> Result<String, String> {
    const START: &str = "<<DOCUMENTATION_CONSTANT:";
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(start) = rest.find(START) {
        let after = &rest[start + START.len()..];
        let Some(end) = after.find(">>") else { break };
        let path = root.join(after[..end].trim());
        let inserted = std::fs::read_to_string(&path).map_err(|e| format!("Couldn't read {:?}: {}", path, e))?;
        out.push_str(&rest[..start]);
        out.push_str(&inserted);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// One written file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenDoc {
    pub path: PathBuf,
    /// False when the file already had this content and was left alone.
    pub changed: bool,
}

/// Writes every source file in `source_dir` to `output_dir` as `<name>-full.mdx` and
/// `<name>-short.mdx`. Files whose content wouldn't change aren't touched.
pub fn write_in_content_docs_between(root: &Path, source_dir: &Path, output_dir: &Path)
                                     -> Result<Vec<WrittenDoc>, String> {
    let mut sources: Vec<PathBuf> = std::fs::read_dir(source_dir).map_err(|e| format!("Couldn't read {:?}: {}", source_dir, e))?
                                                                 .filter_map(|entry| entry.ok().map(|e| e.path()))
                                                                 .filter(|p| {
                                                                     p.is_file()
                                                                     && matches!(p.extension().and_then(|e| e.to_str()),
                                                                                 Some("cdrm" | "mdx" | "md"))
                                                                 })
                                                                 .collect();
    sources.sort();
    std::fs::create_dir_all(output_dir).map_err(|e| format!("Couldn't create {:?}: {}", output_dir, e))?;
    let mut written = Vec::new();
    for source in sources {
        let name = source.file_stem().and_then(|s| s.to_str()).ok_or_else(|| format!("Bad file name {:?}", source))?;
        let content = std::fs::read_to_string(&source).map_err(|e| format!("Couldn't read {:?}: {}", source, e))?;
        let pair = documentation_pair(&replace_documentation_constants(&content, root)?);
        for (format, body) in [("full", &pair.full), ("short", &pair.short)] {
            let path = output_dir.join(format!("{}-{}.mdx", name, format));
            let changed = std::fs::read_to_string(&path).map(|existing| existing != *body).unwrap_or(true);
            if changed {
                std::fs::write(&path, body).map_err(|e| format!("Couldn't write {:?}: {}", path, e))?;
                log::info!("Wrote {:?}", path);
            }
            written.push(WrittenDoc { path, changed });
        }
    }
    Ok(written)
}

/// Writes every in-content doc from [`IN_CONTENT_SOURCE_DIR`] to [`IN_CONTENT_OUTPUT_DIR`].
/// `conundrum_docgen in-content` runs only this.
pub fn write_in_content_docs() -> DocGenResult<()> {
    let root = PathBuf::from(get_workspace_root());
    let written =
        write_in_content_docs_between(&root, &root.join(IN_CONTENT_SOURCE_DIR), &root.join(IN_CONTENT_OUTPUT_DIR))
            .map_err(|e| {
                log::error!("{}", e);
                DocGenError::WriteError(String::from("the in-content documentation"))
            })?;
    let changed = written.iter().filter(|w| w.changed).count();
    println!("Wrote {} in-content documentation files ({} changed).", written.len(), changed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_drops_and_full_unwraps_long_docs() {
        let doc = "# Math\n\nIntro.\n\n```long-docs\nMore detail.\n\nEven more.\n```\n\nOutro.\n";
        let pair = documentation_pair(doc);
        assert_eq!(pair.short, "# Math\n\nIntro.\n\nOutro.\n");
        assert_eq!(pair.full, "# Math\n\nIntro.\n\nMore detail.\n\nEven more.\n\nOutro.\n");
    }

    #[test]
    fn other_blocks_are_kept_whole() {
        let doc = "````md\n```long-docs\nshown as an example\n```\n````\n\n```rhai\nlet x = 1;\n\n\nx\n```\n";
        let pair = documentation_pair(doc);
        assert_eq!(pair.short, doc);
        assert_eq!(pair.full, doc);
    }

    #[test]
    fn longer_fences_and_unclosed_blocks() {
        let doc = "A\n\n````long-docs\nB\n```\nnot a close\n```\n````\nC\n";
        let pair = documentation_pair(doc);
        assert_eq!(pair.short, "A\n\nC\n");
        assert_eq!(pair.full, "A\n\nB\n```\nnot a close\n```\nC\n");
        // Never closed: left as written rather than swallowing the rest of the doc.
        let doc = "A\n```long-docs\nB\n";
        assert_eq!(documentation_pair(doc).short, doc);
    }

    #[test]
    fn writes_pairs_and_constants() {
        let root = std::env::temp_dir().join(format!("in_content_test_{}", std::process::id()));
        let source = root.join("src");
        let out = root.join("out");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(root.join("list.md"), "- one\n").unwrap();
        std::fs::write(source.join("math.cdrm"), "# Math\n\n<<DOCUMENTATION_CONSTANT:list.md>>\n```long-docs\nMore.\n```\n").unwrap();
        std::fs::write(source.join("notes.txt"), "ignored").unwrap();
        let written = write_in_content_docs_between(&root, &source, &out).unwrap();
        assert_eq!(written.len(), 2);
        assert_eq!(std::fs::read_to_string(out.join("math-short.mdx")).unwrap(), "# Math\n\n- one\n");
        assert_eq!(std::fs::read_to_string(out.join("math-full.mdx")).unwrap(), "# Math\n\n- one\n\nMore.\n");
        let again = write_in_content_docs_between(&root, &source, &out).unwrap();
        assert!(again.iter().all(|w| !w.changed), "Unchanged files aren't rewritten");
        std::fs::remove_dir_all(&root).ok();
    }
}
