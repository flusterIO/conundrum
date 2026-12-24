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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Logic,
                                names: vec![EmbeddableComponentName::Logic],
                                categories: vec![ComponentCategory::Computation],
                                description: "Run Rhai code in your note and show the result, like a notebook cell.".to_string(),
                                // Written directly in `src/embedded/component_docs/logic-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.3,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("logic", "<Logic>\n#{1 + 1}\n</Logic>"),
         ComponentSnippet::component("logic-all", "<Logic render=\"all\">\n#{print(\"hello\");}\n</Logic>")
             .with_detail("Shows everything printed, then the result"),
         ComponentSnippet::component("logic-both", "<Logic render=\"both\">\nfn square(x) { x * x }\n\nsquare(#{4})\n</Logic>")
             .with_detail("Shows the code, then the result"),
         ComponentSnippet::component("logic-inline", "<Logic inline>#{1 + 1}</Logic>")
             .with_detail("A result inside a sentence"),
         ComponentSnippet::component("logic-private", "<Logic private>\n#{1 + 1}\n</Logic>")
             .with_detail("Shares nothing with the note's other blocks"),
         ComponentSnippet::component("logic-numpy", "<Logic>\nlet x = sym(\"x\");\n(#{1:x ** 2 * sin(x)}).to_numpy_fn(\"#{2:f}\")\n</Logic>")
             .with_detail("A NumPy function from symbolic math")]
}
