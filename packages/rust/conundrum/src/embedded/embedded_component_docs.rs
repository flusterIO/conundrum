use rust_embed::RustEmbed;

use crate::{
    embedded::{
        embedded_in_content_docs::MDX_DOCUMENTATION_ERROR_TEXT,
        in_content_documentation_id::InContentDocumentationFormat,
    },
    output::general::component_constants::component_ids::EmbeddableComponentId,
};

/// A simple lookup table for the embedded component-specific documentation, written by
/// `conundrum_docgen` to `docs/index/components/` at the repository root as
/// `<id>-<format>.mdx` (see [`EmbeddableComponentId::to_embedded_file_name`]).
#[derive(RustEmbed)]
#[folder = "../../../docs/index/components/"]
pub struct EmbeddedComponentDocs;

impl EmbeddedComponentDocs {
    pub fn read_string(fp: &str) -> Option<String> {
        EmbeddedComponentDocs::get(fp)
            .and_then(|file| String::from_utf8(file.data.into_owned()).ok())
    }

    pub fn get_incontent_docs_by_id(
        id: &EmbeddableComponentId,
        format: &InContentDocumentationFormat,
    ) -> String {
        Self::read_string(&id.to_embedded_file_name(format))
            .unwrap_or_else(|| MDX_DOCUMENTATION_ERROR_TEXT.to_string())
    }
}
