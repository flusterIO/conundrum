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
    EmbeddableComponentConfig { id: EmbeddableComponentId::FigRef,
                                names: vec![EmbeddableComponentName::FigRef],
                                categories: vec![ComponentCategory::SearchAndLinking],
                                description: "Reference a numbered image or plot by its id, so its figure number stays right as the note changes.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: true,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("figure-reference", "<FigRef id=\"#{figure-id}\" />")]
}
