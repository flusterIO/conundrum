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
    EmbeddableComponentConfig { id: EmbeddableComponentId::VolumePlot,
                                names: vec![EmbeddableComponentName::VolumePlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive 3D volumes of a density or any function of x, y and z.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("volume-plot", "<VolumePlot value={(x, y, z) => #{exp(-(x ** 2 + y ** 2 + z ** 2))}} />"),
         ComponentSnippet::component("volume-plot-range", "<VolumePlot value={(x, y, z) => #{1:sin(x) * cos(y) * sin(z)}} valueMin={#{2:0.2}} valueMax={#{3:1}} />")
             .with_detail("Part of a volume, over a chosen range")]
}
