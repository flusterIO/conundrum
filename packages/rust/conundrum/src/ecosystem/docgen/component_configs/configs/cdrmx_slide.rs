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
    EmbeddableComponentConfig { id: EmbeddableComponentId::CDRMXSlide,
                                names: vec![EmbeddableComponentName::CDRMXSlide],
                                categories: vec![ComponentCategory::Layout],
                                description: "One slide of a presentation.".to_string(),
                                // Written directly in `src/embedded/component_docs/cdrmx-slide-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.1,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("slide", "<CDRMXSlide>\n## #{Heading}\n\n#{}\n</CDRMXSlide>").with_detail("A slide"),
         ComponentSnippet::component("slide-center", "<CDRMXSlide center>\n# #{Title}\n#{}\n</CDRMXSlide>")
             .with_detail("A centered title slide")]
}
