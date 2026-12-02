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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Quote,
                                names: vec![EmbeddableComponentName::Quote],
                                categories: vec![ComponentCategory::SearchAndLinking],
                                description: "Insert a quote from a significant person, book, or another source.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/quote/quote_component_documentation.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    Vec::new()
}
