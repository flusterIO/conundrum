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
    EmbeddableComponentConfig { id: EmbeddableComponentId::HrWithChildren,
                                names: vec![EmbeddableComponentName::HrWithChildren],
                                categories: vec![ComponentCategory::Attention],
                                description: "Almost identical to the normal markdown based horizontal rule (the `---` syntax), but this can accept a 'content' property can be used to insert a label into the divider.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/hr/hr_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("divider-with-label", "<Hr> #{Section} </Hr>")]
}
