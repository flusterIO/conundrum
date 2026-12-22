//! Rhai errors in Conundrum notes: the Rhai in `<Logic>` blocks and in arrow-function properties
//! (`y={(x) => sin(x) / x}`), compiled with the same engine notes run with
//! (`conundrum_lang`'s `build_engine`), so the editor reports exactly what rendering would.
//!
//! Other `{…}` property values aren't checked yet: many of them aren't Rhai until properties are
//! migrated to Rhai input, and checking them now would report false errors.

use conundrum_lang::{
    ecosystem::modules::{builtin::builtin_names, import_scanner::imports_in},
    parsers::conundrum::rhai::logic_runtime::build_engine,
};
use rhai::Engine;
use tree_sitter::Tree;

/// Node kinds (from `tree-sitter-conundrum`) whose text is Rhai.
const RHAI_NODE_KINDS: [&str; 2] = ["logic_content", "lambda_body"];

/// A span of the document whose text is Rhai, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RhaiRegion {
    pub start_byte: usize,
    pub end_byte: usize,
}

/// A Rhai compile error, in document bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RhaiError {
    pub start_byte: usize,
    pub end_byte: usize,
    pub message: String,
}

/// The engine notes are evaluated with (print/debug output discarded).
pub fn rhai_engine() -> Engine {
    build_engine(None)
}

/// The Rhai regions of a parsed note, in document order.
pub fn rhai_regions(tree: &Tree) -> Vec<RhaiRegion> {
    let mut regions = Vec::new();
    let mut cursor = tree.walk();
    'walk: loop {
        let node = cursor.node();
        if RHAI_NODE_KINDS.contains(&node.kind()) {
            regions.push(RhaiRegion { start_byte: node.start_byte(), end_byte: node.end_byte() });
            // Rhai regions don't nest: skip this node's children.
        } else if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    regions
}

/// A whole file of Rhai, as a module is.
pub fn whole_text(text: &str) -> RhaiRegion {
    RhaiRegion { start_byte: 0,
                 end_byte: text.len() }
}

/// Imports of built-in modules that don't exist, like a misspelled `"tabel"`. The user's own
/// modules aren't checked: they can still be on their way from another device.
pub fn import_errors(text: &str, regions: &[RhaiRegion]) -> Vec<RhaiError> {
    let mut errors = Vec::new();
    for region in regions {
        let Some(source) = text.get(region.start_byte..region.end_byte) else { continue };
        for import in imports_in(source) {
            let Some(path) = import.path else { continue };
            if path.contains('/') || builtin_names().contains(&path.as_str()) {
                continue;
            }
            errors.push(RhaiError { start_byte: region.start_byte + import.path_range.start,
                                    end_byte: region.start_byte + import.path_range.end,
                                    message: format!("There's no built-in module `{}`. There's `{}`. Your own modules start with `fluster/`.",
                                                     path,
                                                     builtin_names().join("`, `")) });
        }
    }
    errors
}

/// Compiles every Rhai region and returns the errors. Only syntax is checked: functions are
/// shared between a note's Logic blocks and resolved when the note runs.
pub fn rhai_errors(engine: &Engine, text: &str, regions: &[RhaiRegion]) -> Vec<RhaiError> {
    regions.iter()
                      .filter_map(|region| {
                          let source = text.get(region.start_byte..region.end_byte)?;
                          let error = engine.compile(source).err()?;
                          let position = error.1;
                          let offset = match (position.line(), position.position()) {
                              (Some(line), Some(column)) => byte_offset(source, line, column),
                              (Some(line), None) => byte_offset(source, line, 1),
                              _ => source.len(),
                          };
                          let start_byte = region.start_byte + offset;
                          // Underline one character (none at the very end of the region).
                          let width = source[offset..].chars().next().map(char::len_utf8).unwrap_or(0);
                          Some(RhaiError { start_byte,
                                           end_byte: start_byte + width,
                                           message: error.0.to_string() })
                      })
                      .collect()
}

/// The byte offset in `source` of a 1-based Rhai line and character column, clamped to the text.
fn byte_offset(source: &str, line: usize, column: usize) -> usize {
    let mut line_start = 0;
    for _ in 1..line {
        match source[line_start..].find('\n') {
            Some(i) => line_start += i + 1,
            None => return source.len(),
        }
    }
    let rest = &source[line_start..];
    let line_end = rest.find('\n').unwrap_or(rest.len());
    line_start
    + rest[..line_end].char_indices()
                      .nth(column.saturating_sub(1))
                      .map(|(i, _)| i)
                      .unwrap_or(line_end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snippets::parse;

    fn errors(text: &str) -> Vec<RhaiError> {
        rhai_errors(&rhai_engine(), text, &rhai_regions(&parse(text).unwrap()))
    }

    #[test]
    fn a_misspelled_module_is_underlined() {
        let text = "<Logic>\nimport \"tabel\" as t;\nimport \"stats\" as s;\nimport \"fluster/lab\" as lab;\n</Logic>\n";
        let found = import_errors(text, &rhai_regions(&parse(text).unwrap()));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(&text[found[0].start_byte..found[0].end_byte], "tabel");
        assert!(found[0].message.contains("`stats`"), "{found:?}");
    }

    #[test]
    fn a_module_is_checked_as_a_whole() {
        let check = |text: &str| rhai_errors(&rhai_engine(), text, &[whole_text(text)]);
        assert_eq!(check("import \"stats\" as stats;\nexport const G = 9.81;\nprivate fn half(x) { x / 2.0 }\n"), []);
        assert_eq!(check("fn half(x) { x / ; }").len(), 1);
    }

    #[test]
    fn finds_logic_blocks_and_arrow_function_bodies() {
        let text = "<Logic>\nlet a = 1;\n</Logic>\n\n<LinePlot y={(x) => sin(x) / x} big={2} />\n";
        let regions: Vec<&str> =
            rhai_regions(&parse(text).unwrap()).iter().map(|r| &text[r.start_byte..r.end_byte]).collect();
        assert_eq!(regions, ["\nlet a = 1;\n", " sin(x) / x"]);
    }

    #[test]
    fn valid_rhai_has_no_errors() {
        let text = "<Logic>\nfn square(x) { x * x }\nlet m = #{ a: square(2) };\n</Logic>\n\n\
                    <SurfacePlot z={(x, y) => { let r = x * x + y * y; exp(-r) }} />\n";
        assert_eq!(errors(text), []);
    }

    #[test]
    fn reports_a_syntax_error_inside_the_block() {
        let text = "# Title\n\n<Logic>\nlet a = ;\n</Logic>\n";
        let found = errors(text);
        assert_eq!(found.len(), 1, "{found:?}");
        // Inside the Logic block's content, on the broken line.
        let block = text.find("let a").unwrap();
        assert!(found[0].start_byte >= block && found[0].start_byte <= text.find("</Logic>").unwrap(), "{found:?}");
    }

    #[test]
    fn byte_offsets_count_characters() {
        assert_eq!(byte_offset("ab\néx", 2, 2), 5);
        assert_eq!(byte_offset("ab", 5, 1), 2);
    }
}
