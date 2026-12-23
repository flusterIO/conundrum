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
    EmbeddableComponentConfig { id: EmbeddableComponentId::QrCode,
                                names: vec![EmbeddableComponentName::QrCode],
                                categories: vec![ComponentCategory::Media],
                                description: "Show a link, or any other text, as a QR code.".to_string(),
                                // Written directly in `src/embedded/component_docs/qr-code-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("qr-code", "<QRCode value=\"#{https://example.com}\" />")
             .with_detail("A link or any text as a QR code"),
         ComponentSnippet::component("qr-code-sidebar",
                                     "<QRCode value=\"#{https://example.com}\" width=\"small\" sidebar right />")
             .with_detail("Small, beside the text")]
}
