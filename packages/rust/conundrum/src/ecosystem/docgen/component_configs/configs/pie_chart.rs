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
    EmbeddableComponentConfig { id: EmbeddableComponentId::PieChart,
                                names: vec![EmbeddableComponentName::PieChart],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive pie and donut charts.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("pie-chart", "<PieChart labels={[#{\"A\", \"B\", \"C\"}]} values={[#{3, 7, 5}]} />"),
         ComponentSnippet::component("pie-chart-donut", "<PieChart labels={[#{\"A\", \"B\"}]} values={[#{3, 7}]} donut />")
             .with_detail("A donut chart")]
}
