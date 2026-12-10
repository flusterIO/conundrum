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
//!
//! Every user-facing component is offered: those without a hand-written snippet in
//! `conundrum.json` (the plots, for example) get the snippets from their component config
//! (`embeddable_component_configs`), so a new component appears here without editing the JSON.

use conundrum_lang::ecosystem::docgen::component_configs::{
    component_snippet::ComponentSnippet, embeddable_component_config::embeddable_component_configs,
};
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
    snippets.extend(config_component_snippets(&snippets)?);
    Ok(snippets)
}

/// Where component snippets apply: after `<` and letters, anywhere a component can be written.
/// The same rule as the hand-written ones in `conundrum.json`.
const COMPONENT_CONTEXT: &str = "(?P<replace><[A-Za-z]*)$";
const COMPONENT_OUTSIDE: &[&str] = &["fenced_code_block",
                                     "code_span",
                                     "math_block",
                                     "inline_math",
                                     "display_math",
                                     "comment",
                                     "front_matter",
                                     "end_tag",
                                     "string",
                                     "expression",
                                     "logic_content"];

/// The component a snippet label like `<Card>`, `<Image />` or `<Logic inline>` writes.
fn component_of_label(label: &str) -> Option<&str> {
    let name = label.strip_prefix('<')?;
    let end = name.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(name.len());
    (end > 0).then(|| &name[..end])
}

/// Snippets for every component that `existing` has none for, from its component config.
fn config_component_snippets(existing: &[Snippet]) -> Result<Vec<Snippet>, String> {
    let covered: std::collections::HashSet<&str> =
        existing.iter().filter_map(|snippet| component_of_label(&snippet.label)).collect();
    let context = Regex::new(COMPONENT_CONTEXT).map_err(|e| format!("invalid component context: {e}"))?;
    let mut snippets = Vec::new();
    for config in embeddable_component_configs() {
        let names: Vec<String> = config.names.iter().map(|name| name.to_string()).collect();
        if names.iter().any(|name| covered.contains(name.as_str())) {
            continue;
        }
        let primary = &names[0];
        let first_label = config.snippets.first().map(|snippet| snippet.label.clone()).unwrap_or_default();
        for snippet in &config.snippets {
            let body = lsp_snippet_body(&snippet.body);
            let tag = if body.trim_end_matches("$0").trim_end().ends_with("/>") {
                format!("<{primary} />")
            } else {
                format!("<{primary}>")
            };
            // `line-plot-range` → `<LinePlot /> range`: variants stay distinct in the menu.
            let variant = snippet.label.strip_prefix(first_label.as_str()).unwrap_or(&snippet.label).trim_matches('-');
            let label = if variant.is_empty() { tag } else { format!("{tag} {}", variant.replace('-', " ")) };
            snippets.push(Snippet { label,
                                    detail: snippet_detail(snippet, &config.description),
                                    body,
                                    context: context.clone(),
                                    inside: Vec::new(),
                                    outside: COMPONENT_OUTSIDE.iter().map(|kind| kind.to_string()).collect() });
        }
    }
    Ok(snippets)
}

fn snippet_detail(snippet: &ComponentSnippet, description: &str) -> String {
    snippet.detail.clone().unwrap_or_else(|| description.trim().to_string())
}

/// A component config's snippet body (CodeMirror fields: `#{default}`, `#{}`) in LSP snippet
/// syntax (`${1:default}`, `$1`), ending with `$0`. `$` and `\` in the text are escaped, as in
/// `conundrum.json`; inside a placeholder, `}` is too.
fn lsp_snippet_body(body: &str) -> String {
    let escape = |text: &str, in_placeholder: bool| {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            if c == '\\' || c == '$' || (in_placeholder && c == '}') {
                out.push('\\');
            }
            out.push(c);
        }
        out
    };
    let mut out = String::with_capacity(body.len() + 8);
    let mut field = 0;
    let mut rest = body;
    while let Some(start) = rest.find("#{") {
        let Some(len) = rest[start + 2..].find('}') else { break };
        out.push_str(&escape(&rest[..start], false));
        field += 1;
        let default = &rest[start + 2..start + 2 + len];
        if default.is_empty() {
            out.push_str(&format!("${field}"));
        } else {
            out.push_str(&format!("${{{field}:{}}}", escape(default, true)));
        }
        rest = &rest[start + 2 + len + 1..];
    }
    out.push_str(&escape(rest, false));
    out.push_str("$0");
    out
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
    fn every_component_has_a_snippet() {
        let snippets = load_snippets().unwrap();
        for config in embeddable_component_configs() {
            let names: Vec<String> = config.names.iter().map(|name| name.to_string()).collect();
            assert!(snippets.iter().any(|s| component_of_label(&s.label).is_some_and(|c| names.iter().any(|n| n == c))),
                    "no snippet for {}",
                    names[0]);
        }
    }

    #[test]
    fn plots_are_offered_after_a_tag() {
        let offered = labels_at("<Li|\n");
        assert!(offered.contains(&"<LinePlot />".to_string()), "{offered:?}");
        assert!(offered.contains(&"<SurfacePlot />".to_string()), "{offered:?}");
    }

    #[test]
    fn config_fields_become_placeholders() {
        assert_eq!(lsp_snippet_body("<LinePlot y={(x) => #{x ** 2}} />"), "<LinePlot y={(x) => ${1:x ** 2}} />$0");
        assert_eq!(lsp_snippet_body("<Hl>#{content}</Hl>#{}"), "<Hl>${1:content}</Hl>$2$0");
        assert_eq!(lsp_snippet_body("$x$ costs #{\\$5}"), "\\$x\\$ costs ${1:\\\\\\$5}$0");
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
