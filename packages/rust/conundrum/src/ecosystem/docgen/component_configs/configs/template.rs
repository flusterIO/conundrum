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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Template,
                                names: vec![EmbeddableComponentName::Template],
                                categories: vec![ComponentCategory::Computation, ComponentCategory::Layout],
                                description: "Show one of your templates, filled in with data from your note.".to_string(),
                                // Written directly in `src/embedded/component_docs/template-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("template", "<Template id=\"#{lab-report}\" />")
             .with_detail("One of your templates"),
         ComponentSnippet::component("template-data", "<Template id=\"#{lab-report}\" data={#{values}} />")
             .with_detail("Filled in with a map of values")]
}
