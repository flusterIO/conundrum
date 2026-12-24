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
    EmbeddableComponentConfig { id: EmbeddableComponentId::BarChart,
                                names: vec![EmbeddableComponentName::BarChart],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive bar charts of labeled values.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("bar-chart", "<BarChart labels={[#{\"A\", \"B\", \"C\"}]} values={[#{3, 7, 5}]} />"),
         ComponentSnippet::component("bar-chart-dataset", "<BarChart data=\"#{dataset}\" labels=\"#{column}\" values=\"#{column}\" />")
             .with_detail("Columns of a dataset"),
         ComponentSnippet::component("bar-chart-errors", "<BarChart labels={[#{1:\"A\", \"B\", \"C\"}]} values={[#{2:3, 7, 5}]} yError={[#{3:0.4, 0.6, 0.3}]} />")
             .with_detail("Bars with error bars")]
}
