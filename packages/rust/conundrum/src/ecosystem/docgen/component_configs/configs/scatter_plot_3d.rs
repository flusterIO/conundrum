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
    EmbeddableComponentConfig { id: EmbeddableComponentId::ScatterPlot3D,
                                names: vec![EmbeddableComponentName::ScatterPlot3D],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive 3D scatter plots of arrays and datasets.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("scatter-plot-3d", "<ScatterPlot3D x={[#{1, 2, 3}]} y={[#{3, 1, 2}]} z={[#{2, 3, 1}]} />"),
         ComponentSnippet::component("scatter-plot-3d-dataset", "<ScatterPlot3D data=\"#{dataset}\" x=\"#{column}\" y=\"#{column}\" z=\"#{column}\" />")
             .with_detail("Columns of a dataset")]
}
