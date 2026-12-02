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
    EmbeddableComponentConfig { id: EmbeddableComponentId::UtlityContainer,
                                names: vec![EmbeddableComponentName::UtlityContainer],
                                categories: vec![ComponentCategory::Layout],
                                description: "A simple, unstyled utility component that can be used to apply arbitrary styles to content.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/container/utility_container_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 3.0,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("container-center", "<Container centerContent width=\"full\" height=\"fit\" padding=\"medium\">\n\n#{Body}\n\n</Container>")]
}
