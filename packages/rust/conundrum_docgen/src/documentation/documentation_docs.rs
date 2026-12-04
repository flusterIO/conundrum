use crate::traits::DocGenTemplate;
use askama::Template;
use conundrum_lang::embedded::in_content_documentation_id::InContentDocumentationId;
use strum::IntoEnumIterator;

/// One row of the `Docs??` list.
pub struct DocumentationTrigger {
    /// The keyword before the `??`, like `Math`.
    pub keyword: String,
    pub description: String,
    /// A few components that use a property model, as a table cell. Empty for other docs.
    pub used_in: String,
}

/// ## Template (Conundrum)
///
/// The `Docs??` documentation, with its lists of documentation generated from
/// `InContentDocumentationId`, so every documentation command is listed. Property models
/// (`Sizable??`, `Emphasis??`) get their own table; everything else is in the main one.
/// Written to Fluster's `docs/in_content_docs/documentation-docs.mdx`, which
/// `docgen:copyDocumentationToRust` embeds.
#[derive(Template)]
#[template(ext = "jinja", path = "markdown/documentation/documentation_docs.txt")]
pub struct DocumentationDocs {
    pub main_triggers: Vec<DocumentationTrigger>,
    pub property_model_triggers: Vec<DocumentationTrigger>,
}

impl DocGenTemplate for DocumentationDocs {
    fn gather_data() -> Self {
        let mut main_triggers = Vec::new();
        let mut property_model_triggers = Vec::new();
        for id in InContentDocumentationId::iter() {
            let mut trigger = DocumentationTrigger { keyword: id.to_string(),
                                                     description: id.description().to_string(),
                                                     used_in: String::new() };
            match id.property_model_used_in() {
                Some(components) => {
                    let mut cells: Vec<String> = components.iter().map(|c| format!("`{}`", c)).collect();
                    cells.push("etc.".to_string());
                    trigger.used_in = cells.join(", <br /> ");
                    property_model_triggers.push(trigger);
                }
                None => main_triggers.push(trigger),
            }
        }
        Self { main_triggers,
               property_model_triggers }
    }

    fn descriptive_label() -> String {
        String::from("documentation docs")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_every_documentation_command() {
        let docs = DocumentationDocs::gather_data();
        let rendered = docs.render().expect("Renders the documentation docs.");
        for id in InContentDocumentationId::iter() {
            assert!(rendered.contains(&format!("| `{}??` |", id)), "`{}??` isn't listed in `Docs??`.", id);
        }
        assert!(docs.property_model_triggers.iter().all(|t| t.keyword != "Docs"));
    }
}
