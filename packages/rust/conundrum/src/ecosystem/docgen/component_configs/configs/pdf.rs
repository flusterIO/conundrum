use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet,
        embeddable_component_config::EmbeddableComponentConfig,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
};

pub fn config() -> EmbeddableComponentConfig {
    EmbeddableComponentConfig { id: EmbeddableComponentId::Pdf,
                                names: vec![EmbeddableComponentName::Pdf],
                                categories: vec![ComponentCategory::Media],
                                description: "Show a page of a PDF from your library as an image.".to_string(),
                                // Written directly in `src/embedded/component_docs/pdf-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("pdf", "<PDF id=\"#{pdfId}\" page={1} />")
             .with_detail("A page of a PDF from your library"),
         ComponentSnippet::component("pdf-captioned",
                                     "<PDF id=\"#{pdfId}\" page={1} caption=\"#{Caption}\" />")
             .with_detail("With a caption below the page"),
         ComponentSnippet::component("pdf-sidebar",
                                     "<PDF id=\"#{pdfId}\" page={1} sidebar right caption=\"#{Caption}\" />")
             .with_detail("Beside the text")]
}
