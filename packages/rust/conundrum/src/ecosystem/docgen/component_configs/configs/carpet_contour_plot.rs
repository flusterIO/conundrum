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
    EmbeddableComponentConfig { id: EmbeddableComponentId::CarpetContourPlot,
                                names: vec![EmbeddableComponentName::CarpetContourPlot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive contours over a curved grid.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("carpet-contour-plot", "<CarpetContourPlot x={(a, b) => #{1:a * cos(b)}} y={(a, b) => #{2:a * sin(b)}} z={(a, b) => #{3:a ** 2}} aMin={#{4:1}} aMax={#{5:3}} bMax={#{6:3.14}} />")]
}
