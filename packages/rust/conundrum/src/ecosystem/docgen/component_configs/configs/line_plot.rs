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
    EmbeddableComponentConfig { id: EmbeddableComponentId::LinePlot,
                                names: vec![EmbeddableComponentName::LinePlot, EmbeddableComponentName::Plot],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Media],
                                description: "Interactive line plots of functions, arrays and datasets.".to_string(),
                                // Written directly in `src/embedded/component_docs/`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("line-plot", "<LinePlot y={(x) => #{x ** 2}} />"),
         ComponentSnippet::component("line-plot-range", "<LinePlot y={(x) => #{sin(x)}} xMin={#{-6.28}} xMax={#{6.28}} />")
             .with_detail("A function over a chosen range"),
         ComponentSnippet::component("line-plot-compare", "<LinePlot y={(x) => #{sin(x)}} label=\"#{sin}\" y2={(x) => #{cos(x)}} label2=\"#{cos}\" />")
             .with_detail("Two functions with a legend"),
         ComponentSnippet::component("line-plot-data", "<LinePlot x={[#{1, 2, 3, 4}]} y={[#{1, 4, 9, 16}]} markers />")
             .with_detail("Data from arrays"),
         ComponentSnippet::component("line-plot-dataset", "<LinePlot data=\"#{dataset}\" x=\"#{time}\" y=\"#{value}\" />")
             .with_detail("Columns of a dataset"),
         ComponentSnippet::component("line-plot-parametric", "<LinePlot xt={(t) => #{cos(t)}} yt={(t) => #{sin(t)}} />")
             .with_detail("A parametric curve"),
         ComponentSnippet::component("line-plot-figure", "<LinePlot id=\"#{figure-id}\" caption=\"#{Caption.}\" y={(x) => #{x ** 2}} />")
             .with_detail("A numbered figure")]
}
