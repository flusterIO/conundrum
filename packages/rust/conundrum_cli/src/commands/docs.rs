//! `cdrm docs`: Conundrum's in-content documentation (`Logic??`, `Syntax?`, …), printed to the
//! terminal.

use anyhow::{bail, Result};
use conundrum_lang::{
    embedded::in_content_documentation_id::InContentDocumentationId,
    output::general::component_constants::component_names::EmbeddableComponentName,
    parsers::conundrum::docs::docs_model::ParsedInspectionRequest,
};
use strum::IntoEnumIterator;

use crate::commands::print::print_conundrum;

/// Prints the docs a note would show for `Keyword??` (or `Keyword?` with `short`). The docs are
/// rendered on their own, not inside the documentation container a note puts them in.
pub fn print_docs(keyword: &str, short: bool, images: bool) -> Result<()> {
    let request = ParsedInspectionRequest {
        keyword: keyword.to_string(),
        level: if short { 1 } else { 2 },
        full_match: format!("{}{}", keyword, if short { "?" } else { "??" }),
    };
    match request.get_content() {
        Some(content) => print_conundrum(content, images),
        None => bail!(
            "There are no docs for `{}`. Try one of these:\n{}",
            keyword,
            available().join(", ")
        ),
    }
}

/// Every keyword with docs: the documentation topics, then the components.
fn available() -> Vec<String> {
    InContentDocumentationId::iter()
        .map(|id| id.to_string())
        .chain(EmbeddableComponentName::iter().map(|name| name.to_string()))
        .collect()
}
