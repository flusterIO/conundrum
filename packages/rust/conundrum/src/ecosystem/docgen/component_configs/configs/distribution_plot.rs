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
    EmbeddableComponentConfig { id: EmbeddableComponentId::DistributionPlot,
                                names: vec![EmbeddableComponentName::DistributionPlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive histograms with a violin, box or rug plot above them.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("distribution-plot", "<DistributionPlot x={[#{1, 2, 2, 3, 3, 3, 4}]} />"),
         ComponentSnippet::component("distribution-plot-dataset", "<DistributionPlot data=\"#{1:dataset}\" x=\"#{2:column}\" groupBy=\"#{3:column}\" marginal=\"#{4:violin}\" />")
             .with_detail("A column of a dataset, split into groups")]
}
