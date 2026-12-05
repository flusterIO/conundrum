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
    EmbeddableComponentConfig { id: EmbeddableComponentId::LocalVideo,
                                names: vec![EmbeddableComponentName::LocalVideo],
                                categories: vec![ComponentCategory::Media],
                                description: "Play a video from your library, or from a URL, right in the note.".to_string(),
                                // Written directly in `src/embedded/component_docs/video-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("video", "<Video id=\"#{videoId}\" />"),
         ComponentSnippet::component("video-titled", "<Video id=\"#{videoId}\" title=\"#{Caption}\" />")
             .with_detail("With a caption"),
         ComponentSnippet::component("video-url", "<Video src=\"#{https://example.com/video.mp4}\" />")
             .with_detail("From a URL instead of your library")]
}
