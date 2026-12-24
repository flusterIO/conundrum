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
    EmbeddableComponentConfig { id: EmbeddableComponentId::SurfacePlot,
                                names: vec![EmbeddableComponentName::SurfacePlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive 3D surfaces of functions of x and y.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("surface-plot", "<SurfacePlot z={(x, y) => #{sin(x) * cos(y)}} />"),
         ComponentSnippet::component("surface-plot-themed", "<SurfacePlot z={(x, y) => #{x ** 2 - y ** 2}} theme=\"#{viridis}\" contours />")
             .with_detail("A themed surface with contour lines"),
         ComponentSnippet::component("surface-plot-camera", "<SurfacePlot z={(x, y) => #{1:x ** 2 - y ** 2}} camera={[#{2:45, 30}]} />")
             .with_detail("A surface seen from a chosen angle")]
}
