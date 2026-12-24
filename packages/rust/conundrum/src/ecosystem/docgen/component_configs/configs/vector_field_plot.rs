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
    EmbeddableComponentConfig { id: EmbeddableComponentId::VectorFieldPlot,
                                names: vec![EmbeddableComponentName::VectorFieldPlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive 3D vector fields, as cones colored by magnitude.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("vector-field-plot", "<VectorFieldPlot u={(x, y, z) => #{1:-y}} v={(x, y, z) => #{2:x}} w={(x, y, z) => #{3:0.2 * z}} normalize />"),
         ComponentSnippet::component("vector-field-plot-dataset", "<VectorFieldPlot data=\"#{1:dataset}\" x=\"#{2:column}\" y=\"#{3:column}\" z=\"#{4:column}\" u=\"#{5:column}\" v=\"#{6:column}\" w=\"#{7:column}\" />")
             .with_detail("Columns of a dataset")]
}
