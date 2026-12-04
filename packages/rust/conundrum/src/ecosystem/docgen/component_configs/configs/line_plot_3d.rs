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
    EmbeddableComponentConfig { id: EmbeddableComponentId::LinePlot3D,
                                names: vec![EmbeddableComponentName::LinePlot3D],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive 3D curves, from parametric functions or data.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("line-plot-3d", "<LinePlot3D xt={(t) => #{cos(t)}} yt={(t) => #{sin(t)}} zt={(t) => #{t / 6}} tMax={#{18.85}} />")]
}
