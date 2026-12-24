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
    EmbeddableComponentConfig { id: EmbeddableComponentId::ScatterPlot,
                                names: vec![EmbeddableComponentName::ScatterPlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive scatter plots of arrays, datasets and functions.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("scatter-plot", "<ScatterPlot x={[#{1, 2, 3, 4}]} y={[#{2, 1, 4, 3}]} />"),
         ComponentSnippet::component("scatter-plot-dataset", "<ScatterPlot data=\"#{dataset}\" x=\"#{column}\" y=\"#{column}\" colorBy=\"#{column}\" />")
             .with_detail("Columns of a dataset, colored by a third"),
         ComponentSnippet::component("scatter-plot-errors", "<ScatterPlot x={[#{1:1, 2, 3}]} y={[#{2:2, 4, 5}]} yError={[#{3:0.3, 0.2, 0.4}]} />")
             .with_detail("Points with error bars")]
}
