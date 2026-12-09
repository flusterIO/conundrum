//! Snippet completions for Conundrum notes: the same snippets, with the same rules, as Fluster's
//! editor (`conundrum_helix`, whose patched Helix expands them itself). Stock Helix and other
//! editors get them from this server as LSP completions.
//!
//! `snippets/*.json` are copies of Fluster's (`just sync-helix-assets` refreshes them). Each
//! snippet has:
//!
//! - `context`: a regex the text from the start of the line to the cursor must match. Its named
//!   group `replace` (if any) is the typed text the snippet replaces.
//! - `inside` / `outside`: syntax node kinds (from `tree-sitter-conundrum`) the cursor must /
//!   must not be in. Only nodes that strictly contain the cursor count, so right after `$x$` the
//!   cursor is no longer in the math.

use regex::Regex;
use serde::Deserialize;
use tree_sitter::{Parser, Tree};

const CONUNDRUM_SNIPPETS: &str = include_str!("../snippets/conundrum.json");
/// Generated in the Fluster repo by scripts/generate_math_snippets.py.
const CONUNDRUM_MATH_SNIPPETS: &str = include_str!("../snippets/conundrum_math.json");

#[derive(Deserialize)]
struct SnippetDefinition {
    label: String,
    detail: String,
    body: String,
    context: String,
    #[serde(default)]
    inside: Vec<String>,
    #[serde(default)]
    outside: Vec<String>,
    // `auto` (expand without the menu) only exists in Fluster's editor: here those snippets are
    // ordinary completions, so the field is ignored.
}

/// A snippet with its `context` compiled.
pub struct Snippet {
    pub label: String,
    pub detail: String,
    /// LSP snippet syntax (`$1`, `${1:id}`, `\$`), which is also Helix's.
    pub body: String,
    context: Regex,
    inside: Vec<String>,
    outside: Vec<String>,
}

impl Snippet {
    fn applies_within(&self, enclosing_kinds: &[&str]) -> bool {
        let is_inside = |kinds: &[String]| kinds.iter().any(|kind| enclosing_kinds.contains(&kind.as_str()));
        (self.inside.is_empty() || is_inside(&self.inside)) && !is_inside(&self.outside)
    }
}

/// A snippet that applies at the cursor.
pub struct SnippetMatch<'a> {
    pub snippet: &'a Snippet,
    /// The typed text (just before the cursor) that the snippet replaces.
    pub replace: &'a str,
}

/// The bundled Conundrum snippets.
pub fn load_snippets() -> Result<Vec<Snippet>, String> {
    let mut snippets = Vec::new();
    for (name, json) in [("conundrum.json", CONUNDRUM_SNIPPETS), ("conundrum_math.json", CONUNDRUM_MATH_SNIPPETS)] {
        let definitions: Vec<SnippetDefinition> =
            serde_json::from_str(json).map_err(|e| format!("invalid snippet file {name}: {e}"))?;
        for definition in definitions {
            let context = Regex::new(&definition.context)
                .map_err(|e| format!("invalid context for snippet {}: {e}", definition.label))?;
            snippets.push(Snippet { label: definition.label,
                                    detail: definition.detail,
                                    body: definition.body,
                                    context,
                                    inside: definition.inside,
                                    outside: definition.outside });
        }
    }
    Ok(snippets)
}

/// Parses a Conundrum document with the tree-sitter grammar.
pub fn parse(text: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_conundrum::LANGUAGE.into()).ok()?;
    parser.parse(text, None)
}

/// Kinds of the nodes that strictly contain `byte` (start before it, end after it), innermost
/// first.
pub fn enclosing_node_kinds(tree: &Tree, byte: usize) -> Vec<&'static str> {
    let mut kinds = Vec::new();
    let mut node = tree.root_node().descendant_for_byte_range(byte, byte);
    while let Some(current) = node {
        if current.start_byte() < byte && byte < current.end_byte() {
            kinds.push(current.kind());
        }
        node = current.parent();
    }
    kinds
}

/// The snippets that apply with `before_cursor` (the line up to the cursor) typed, inside nodes of
/// `enclosing_kinds`.
pub fn matching_snippets<'a>(snippets: &'a [Snippet],
                             before_cursor: &'a str,
                             enclosing_kinds: &[&str])
                             -> Vec<SnippetMatch<'a>> {
    snippets.iter()
            .filter(|snippet| snippet.applies_within(enclosing_kinds))
            .filter_map(|snippet| {
                let captures = snippet.context.captures(before_cursor)?;
                let replace = captures.name("replace").map(|typed| typed.as_str()).unwrap_or("");
                // The replaced text must end at the cursor, or the edit would be wrong.
                let replace = if before_cursor.ends_with(replace) { replace } else { "" };
                Some(SnippetMatch { snippet, replace })
            })
            .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Labels of the snippets offered with the cursor at `|`.
    fn labels_at(marked: &str) -> Vec<String> {
        let byte = marked.find('|').unwrap();
        let text = marked.replacen('|', "", 1);
        let snippets = load_snippets().unwrap();
        let tree = parse(&text).unwrap();
        let line_start = text[..byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let kinds = enclosing_node_kinds(&tree, byte);
        matching_snippets(&snippets, &text[line_start..byte], &kinds).iter()
                                                                     .map(|m| m.snippet.label.clone())
                                                                     .collect()
    }

    #[test]
    fn bundled_snippets_load() {
        assert!(!load_snippets().unwrap().is_empty());
    }

    #[test]
    fn math_block_snippet_at_line_start() {
        assert!(labels_at("# Title\n\nma|\n").contains(&"math".to_string()));
    }

    #[test]
    fn math_shortcuts_are_offered_in_math() {
        assert!(labels_at("$$\nx**|\n$$\n").contains(&"**".to_string()));
        assert!(labels_at("Inline $a_1 =>|$ here.\n").contains(&"=>".to_string()));
        assert!(!labels_at("$$\na <=>|\n$$\n").contains(&"=>".to_string()));
        let in_math = labels_at("$$\nq|\n$$\n");
        assert!(in_math.contains(&"\\quad".to_string()) && in_math.contains(&"\\sin".to_string()), "{in_math:?}");
        assert!(!labels_at("Not math **|\n").contains(&"**".to_string()));
    }

    #[test]
    fn no_block_snippets_in_code() {
        assert!(!labels_at("```rust\nma|\n```\n").contains(&"math".to_string()));
    }
}
