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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Card,
                                names: vec![EmbeddableComponentName::Card],
                                categories: vec![ComponentCategory::Layout],
                                description: "A subtle layout with a title, an optional subtitle and a body.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/card/card_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.8,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("card", "<Card title=\"#{My card}\" >\n\n#{Body}\n\n</Card>"),
         ComponentSnippet::component("card-with-desc", "<Card title=\"#{My card}\" desc=\"#{My optional description}\">\n\n#{Body}\n\n</Card>")]
}
