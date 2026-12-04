use rust_embed::RustEmbed;

use crate::{
    embedded::{
        embedded_in_content_docs::MDX_DOCUMENTATION_ERROR_TEXT,
        in_content_documentation_id::InContentDocumentationFormat,
    },
    output::general::component_constants::component_ids::EmbeddableComponentId,
};

/// A simple lookup table for the embedded component-specific documentation, written by
/// `conundrum_docgen` to `src/embedded/component_pages/` as `<id>-<format>.mdx` (see
/// [`EmbeddableComponentId::to_embedded_file_name`]). They live inside the crate so they're
/// part of the published package.
#[derive(RustEmbed)]
#[folder = "src/embedded/component_pages/"]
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
