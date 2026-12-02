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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Tab,
                                names: vec![EmbeddableComponentName::Tab],
                                categories: vec![ComponentCategory::Layout],
                                description: "This component works uniquely inside of a `Tabs` provider.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/tabs/tab_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.8,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("tab-item", super::tabs::tabs_string(1))]
}
