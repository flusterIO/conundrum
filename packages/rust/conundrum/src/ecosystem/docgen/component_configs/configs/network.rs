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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Network,
                                names: vec![EmbeddableComponentName::Network],
                                categories: vec![ComponentCategory::SearchAndLinking],
                                description: "An interactive 3D graph of the notes related to a note, or of every note.".to_string(),
                                // Written directly in `src/embedded/component_docs/network-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("network", "<Network />").with_detail("The notes this note leads to"),
         ComponentSnippet::component("network-strategy", "<Network strategy={[\"link\", \"tag\"]} />")
             .with_detail("Related by links and tags"),
         ComponentSnippet::component("network-all", "<Network strategy=\"all\" />")
             .with_detail("Every note and every link"),
         ComponentSnippet::component("network-zoom", "<Network zoom={#{2}} />")
             .with_detail("Starts closer to the note"),
         ComponentSnippet::component("network-origin", "<Network origin=\"#{noteId}\" />")
             .with_detail("Another note's network")]
}
