use rust_embed::RustEmbed;

use crate::{
    ecosystem::docgen::component_configs::embeddable_component_config::embeddable_component_configs,
    embedded::in_content_documentation_id::{InContentDocumentationFormat, InContentDocumentationId},
};


/// A simple lookup table for the embedded documentation that isn't related to any specific
/// component.
#[derive(RustEmbed)]
#[folder = "src/embedded/in_content_docs/"]
pub struct EmbeddedInContentDocs;

pub static MDX_DOCUMENTATION_ERROR_TEXT: &str = r#"
## Error

An error occurred while gathering this documentation. If this continues, please report an issue.
"#;

impl EmbeddedInContentDocs {
    pub fn read_string(fp: &str) -> Option<String> {
        if let Some(res) = EmbeddedInContentDocs::get(fp)
           && let Ok(body) = std::str::from_utf8(res.data.as_ref())
        {
            Some(body.to_string())
        } else {
            None
        }
    }

    /// The `Components??` table, built from the Rust component configs so it
    /// always lists every component (plots included) instead of going stale.
    pub fn component_list(format: &InContentDocumentationFormat) -> String {
        let mut out = String::from("\n## Components\n\n");
        if matches!(format, InContentDocumentationFormat::Full) {
            out.push_str("All components have provided snippets and documentation available via the `??` syntax.\n\n");
        }
        out.push_str("| Component | Description |\n| --------- | ----------- |\n");
        for config in embeddable_component_configs() {
            let names = config.names
                              .iter()
                              .map(|n| format!("`{}`", n))
                              .collect::<Vec<_>>()
                              .join(",<br />");
            let description = config.description.trim().replace('|', "\\|").replace('\n', " ");
            out.push_str(&format!("| {} | {} |\n", names, description));
        }
        out
    }

    pub fn get_incontent_docs_by_id(id: &InContentDocumentationId, format: &InContentDocumentationFormat) -> String {
        if matches!(id, InContentDocumentationId::Components) {
            return EmbeddedInContentDocs::component_list(format);
        }
        if let Some(res) = EmbeddedInContentDocs::get(&id.to_embedded_file_name(format))
           && let Ok(body) = std::str::from_utf8(res.data.as_ref())
        {
            return body.to_string();
        }
        MDX_DOCUMENTATION_ERROR_TEXT.to_string()
    }
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator;

    use super::*;

    #[test]
    fn gets_in_content_docs_by_id() {
        for format_name in InContentDocumentationFormat::iter() {
            for id in InContentDocumentationId::iter() {
                let res = EmbeddedInContentDocs::get_incontent_docs_by_id(&id, &format_name);
                assert!(!res.is_empty(), "Found non-empty content for the component with the id {}", id);
                assert!(res != MDX_DOCUMENTATION_ERROR_TEXT,
                        "Received proper text content for the component with the id '{}' and format {}",
                        id,
                        format_name);
            }
        }
        // assert_eq!(result, 4);
    }

    #[test]
    fn component_list_includes_every_component() {
        for format in InContentDocumentationFormat::iter() {
            let list = EmbeddedInContentDocs::get_incontent_docs_by_id(&InContentDocumentationId::Components, &format);
            for config in embeddable_component_configs() {
                let name = format!("`{}`", config.primary_name());
                assert!(list.contains(&name), "{} missing from the Components list", name);
            }
            assert!(list.contains("`LinePlot`") || list.contains("Plot`"), "plots missing:\n{}", list);
        }
    }
}
