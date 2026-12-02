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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Youtube,
                                names: vec![EmbeddableComponentName::Youtube],
                                categories: vec![ComponentCategory::Media],
                                description: "Embed youtube videos directly in your notes".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/media/youtube/youtube_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("youtube", "<Youtube url=\"#{videoUrl}\" />")]
}
