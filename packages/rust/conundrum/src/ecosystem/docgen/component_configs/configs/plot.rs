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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Plot,
                                names: vec![EmbeddableComponentName::Plot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Plot functions and parametric curves, drawn straight from their formulas.".to_string(),
                                // Written directly in `src/embedded/component_docs/plot-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("plot", "<Plot fn={(x) => #{x ** 2}} />"),
         ComponentSnippet::component("plot-range", "<Plot fn={(x) => #{sin(x)}} xMin={#{-6.28}} xMax={#{6.28}} />")
             .with_detail("A function over a chosen range"),
         ComponentSnippet::component("plot-compare",
                                     "<Plot fn={(x) => #{sin(x)}} label=\"#{sin}\" fn2={(x) => #{cos(x)}} label2=\"#{cos}\" />")
             .with_detail("Two functions with a legend"),
         ComponentSnippet::component("plot-parametric", "<Plot xt={(t) => #{cos(t)}} yt={(t) => #{sin(t)}} />")
             .with_detail("A parametric curve")]
}
