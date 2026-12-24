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
    EmbeddableComponentConfig { id: EmbeddableComponentId::QuiverPlot,
                                names: vec![EmbeddableComponentName::QuiverPlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive 2D vector fields, as arrows colored by magnitude.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("quiver-plot", "<QuiverPlot u={(x, y) => #{1:-y}} v={(x, y) => #{2:x}} normalize />"),
         ComponentSnippet::component("quiver-plot-dataset", "<QuiverPlot data=\"#{1:dataset}\" x=\"#{2:column}\" y=\"#{3:column}\" u=\"#{4:column}\" v=\"#{5:column}\" />")
             .with_detail("Columns of a dataset")]
}
