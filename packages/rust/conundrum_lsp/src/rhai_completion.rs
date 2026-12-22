//! Rhai completions: inside `<Logic>` blocks, arrow-function bodies and `{…}` property values,
//! offer the functions the note can call (everything registered on the engine notes run with,
//! from Rhai's own metadata, plus the note's own `fn`s) and Rhai's keywords.

use std::collections::BTreeMap;

use regex::Regex;
use rhai::Engine;
use tree_sitter::Tree;

/// Node kinds whose text is (or will be) Rhai.
const RHAI_NODE_KINDS: [&str; 3] = ["logic_content", "lambda_body", "expression"];

const KEYWORDS: [&str; 25] = ["let", "const", "fn", "if", "else", "switch", "for", "in", "while", "loop", "do", "until",
                              "break", "continue", "return", "throw", "try", "catch", "true", "false", "this",
                              "private", "import", "export", "as"];

/// A function the note can call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RhaiFunction {
    pub name: String,
    /// Signatures, one per overload, e.g. `linspace(start: f64, end: f64, count: i64) -> Array`.
    pub signatures: Vec<String>,
    /// Defined in one of the note's Logic blocks, not registered on the engine.
    pub from_note: bool,
}

/// Every named function registered on `engine` (Conundrum's helpers and Rhai's standard library),
/// by name. Operators are left out.
pub fn engine_functions(engine: &Engine) -> Vec<RhaiFunction> {
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for signature in engine.gen_fn_signatures(true) {
        let signature = signature.trim().trim_start_matches("fn ").to_string();
        let Some(name) = signature.split('(').next().map(|n| n.trim().to_string()) else {
            continue;
        };
        // Functions of a module (`Const::unit`) only work with their module: completed after `Const::`.
        if is_identifier(&name) && !name.starts_with("get$") && !name.starts_with("set$") {
            let overloads = by_name.entry(name).or_default();
            if !overloads.contains(&signature) {
                overloads.push(signature);
            }
        }
    }
    by_name.into_iter()
           .map(|(name, signatures)| RhaiFunction { name,
                                                    signatures,
                                                    from_note: false })
           .collect()
}

/// The code in each of the note's Logic blocks.
pub fn logic_sources<'a>(text: &'a str, tree: &Tree) -> Vec<&'a str> {
    nodes_of_kind(tree, "logic_content").into_iter().filter_map(|(start, end)| text.get(start..end)).collect()
}

/// The `fn`s defined in `sources`: a note's Logic blocks, where they're callable from every Rhai
/// region, or a module's code.
pub fn defined_functions(sources: &[&str]) -> Vec<RhaiFunction> {
    let definition = Regex::new(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)").expect("valid regex");
    let mut found: Vec<RhaiFunction> = Vec::new();
    for source in sources {
        for captures in definition.captures_iter(source) {
            let name = captures[1].to_string();
            let signature = format!("{}({})", name, captures[2].trim());
            match found.iter_mut().find(|f| f.name == name) {
                Some(existing) if !existing.signatures.contains(&signature) => existing.signatures.push(signature),
                Some(_) => {}
                None => found.push(RhaiFunction { name,
                                                  signatures: vec![signature],
                                                  from_note: true }),
            }
        }
    }
    found
}

/// Whether the cursor (a byte offset) is inside Rhai. The end counts, so typing at the end of a
/// Logic block, right before `</Logic>`, still completes.
pub fn in_rhai_region(tree: &Tree, byte: usize) -> bool {
    let mut node = tree.root_node().descendant_for_byte_range(byte.saturating_sub(1), byte);
    while let Some(current) = node {
        if RHAI_NODE_KINDS.contains(&current.kind()) && current.start_byte() < byte && byte <= current.end_byte() {
            // An `expression` only counts inside a property: `{…}` elsewhere isn't Rhai.
            if current.kind() != "expression" || has_ancestor(current, "property") {
                return true;
            }
        }
        node = current.parent();
    }
    false
}

/// The module whose members are being completed, if the identifier being typed follows
/// `Module::` (e.g. `Const::` in `Const::mu`).
pub fn module_before<'a>(before_cursor: &'a str, prefix: &str) -> Option<&'a str> {
    let before = before_cursor[..before_cursor.len() - prefix.len()].strip_suffix("::")?;
    let module = identifier_prefix(before);
    (!module.is_empty()).then_some(module)
}

/// Whether the cursor is in a comment or a `"…"` string that starts on its line, where a menu of
/// functions would only be in the way.
pub fn in_text(before_cursor: &str) -> bool {
    let mut quoted = false;
    let mut chars = before_cursor.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted => {
                chars.next();
            }
            '"' => quoted = !quoted,
            '/' if !quoted && chars.peek() == Some(&'/') => return true,
            _ => {}
        }
    }
    quoted
}

/// The identifier being typed: the letters, digits and `_` just before the cursor.
pub fn identifier_prefix(before_cursor: &str) -> &str {
    let start = before_cursor.char_indices()
                             .rev()
                             .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
                             .last()
                             .map(|(i, _)| i)
                             .unwrap_or(before_cursor.len());
    &before_cursor[start..]
}

pub fn keywords() -> &'static [&'static str] {
    &KEYWORDS
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_') && chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn has_ancestor(node: tree_sitter::Node, kind: &str) -> bool {
    let mut parent = node.parent();
    while let Some(current) = parent {
        if current.kind() == kind {
            return true;
        }
        parent = current.parent();
    }
    false
}

fn nodes_of_kind(tree: &Tree, kind: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut cursor = tree.walk();
    'walk: loop {
        let node = cursor.node();
        if node.kind() == kind {
            found.push((node.start_byte(), node.end_byte()));
        } else if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rhai_diagnostics::rhai_engine, snippets::parse};

    fn in_rhai(marked: &str) -> bool {
        let byte = marked.find('|').unwrap();
        let text = marked.replacen('|', "", 1);
        in_rhai_region(&parse(&text).unwrap(), byte)
    }

    #[test]
    fn knows_where_rhai_is() {
        assert!(in_rhai("<Logic>\nlet a = li|\n</Logic>\n"));
        assert!(in_rhai("<Logic>\nlet a = li|</Logic>\n"));
        assert!(in_rhai("<LinePlot y={(x) => si|} />\n"));
        assert!(in_rhai("<Card size={li|} />\n"));
        assert!(!in_rhai("Some li|text.\n"));
        assert!(!in_rhai("<Card title=\"li|\" />\n"));
    }

    #[test]
    fn knows_strings_and_comments() {
        for text in ["print(\"a.", "let a = 1; // so.", "\"a\\\" b.", "// \"a\" "] {
            assert!(in_text(text), "{text}");
        }
        for text in ["t.", "print(\"a\", t.", "a / b.", "\"http://x\" + t."] {
            assert!(!in_text(text), "{text}");
        }
    }

    #[test]
    fn lists_registered_functions() {
        let functions = engine_functions(&rhai_engine());
        let names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
        assert!(names.contains(&"linspace"), "{names:?}");
        assert!(names.contains(&"sin"), "{names:?}");
        assert!(names.iter().all(|n| is_identifier(n)), "{names:?}");
    }

    #[test]
    fn finds_the_notes_functions() {
        let text = "<Logic>\nfn square(x) { x * x }\nfn add(a, b) { a + b }\n</Logic>\n";
        let functions = defined_functions(&logic_sources(text, &parse(text).unwrap()));
        let signatures: Vec<&str> = functions.iter().map(|f| f.signatures[0].as_str()).collect();
        assert_eq!(signatures, ["square(x)", "add(a, b)"]);
    }

    #[test]
    fn module_members_are_completed_after_the_module() {
        assert_eq!(module_before("let x = Const::mu", "mu"), Some("Const"));
        assert_eq!(module_before("let x = Const::", ""), Some("Const"));
        assert_eq!(module_before("let x = mu", "mu"), None);
        assert!(!engine_functions(&rhai_engine()).iter().any(|f| f.name.contains("::")));
    }

    #[test]
    fn identifier_prefix_stops_at_non_word_characters() {
        assert_eq!(identifier_prefix("let a = lin"), "lin");
        assert_eq!(identifier_prefix("sin(x) + "), "");
        assert_eq!(identifier_prefix("x_1"), "x_1");
    }
}
