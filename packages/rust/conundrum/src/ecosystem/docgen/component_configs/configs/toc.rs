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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Toc,
                                names: vec![EmbeddableComponentName::Toc],
                                categories: vec![ComponentCategory::Layout],
                                description: "Embed a navigable table of contents component in your note".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/toc/toc_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("table-of-contents", "<Toc />")]
}
