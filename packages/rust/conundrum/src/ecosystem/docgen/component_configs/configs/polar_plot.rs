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
    EmbeddableComponentConfig { id: EmbeddableComponentId::PolarPlot,
                                names: vec![EmbeddableComponentName::PolarPlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive polar curves, points, areas and wind roses.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("polar-plot", "<PolarPlot r={(theta) => #{1 + cos(theta)}} />"),
         ComponentSnippet::component("polar-plot-bars", "<PolarPlot theta={[#{1:\"N\", \"E\", \"S\", \"W\"}]} r={[#{2:4, 2, 1, 3}]} kind=\"bars\" />")
             .with_detail("A wind rose")]
}
