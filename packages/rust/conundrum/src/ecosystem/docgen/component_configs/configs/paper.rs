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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Paper,
                                names: vec![EmbeddableComponentName::Paper],
                                categories: vec![ComponentCategory::Media],
                                description: "Embed a page of a note's paper, drawn in Fluster, as an image.".to_string(),
                                // Written directly in `src/embedded/component_docs/paper-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("paper", "<Paper page={1} />")
             .with_detail("A page of this note's paper"),
         ComponentSnippet::component("paper-note", "<Paper note=\"#{noteId}\" page={1} />")
             .with_detail("A page of another note's paper"),
         ComponentSnippet::component("paper-titled",
                                     "<Paper page={1} title=\"#{Title}\" caption=\"#{Caption}\" />")
             .with_detail("With a title and a caption")]
}
