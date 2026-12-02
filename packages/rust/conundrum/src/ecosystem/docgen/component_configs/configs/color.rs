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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Color,
                                names: vec![EmbeddableComponentName::Color],
                                categories: vec![ComponentCategory::Media],
                                description: "Great for UI & Design workflows, create and label colors or groups of colors either inline or block level.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/color/color_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("color", "<Color color=\"#{royalblue}\" />"),
         ComponentSnippet::component("color-inline", "<Color color=\"#{royalblue}\" inline />")]
}
