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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Model,
                                names: vec![EmbeddableComponentName::Model],
                                categories: vec![ComponentCategory::Media],
                                description: "Embed a 3D model from your library, captured on the iPad or imported.".to_string(),
                                // Written directly in `src/embedded/component_docs/model-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("model", "<Model id=\"#{modelId}\" />"),
         ComponentSnippet::component("model-titled", "<Model id=\"#{modelId}\" title=\"#{My model}\" />")
             .with_detail("With a label on the card"),
         ComponentSnippet::component("model-turntable", "<Model id=\"#{modelId}\" rotation=\"turntable\" />")
             .with_detail("Spins around; tilting springs back level")]
}
