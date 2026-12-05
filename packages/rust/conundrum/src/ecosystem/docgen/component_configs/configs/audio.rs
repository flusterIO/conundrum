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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Audio,
                                names: vec![EmbeddableComponentName::Audio],
                                categories: vec![ComponentCategory::Media],
                                description: "Embed an audio recording from your library, and link to moments in it.".to_string(),
                                // Written directly in `src/embedded/component_docs/audio-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("audio", "<Audio id=\"#{recordingId}\" />"),
         ComponentSnippet::component("audio-titled", "<Audio id=\"#{recordingId}\" title=\"#{Lecture 1}\" />")
             .with_detail("With a label on the card")]
}
