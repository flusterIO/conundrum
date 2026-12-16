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
    EmbeddableComponentConfig { id: EmbeddableComponentId::CDRMXPresentation,
                                names: vec![EmbeddableComponentName::CDRMXPresentation],
                                categories: vec![ComponentCategory::Layout],
                                description: "A slideshow: slides one at a time on a 16:9 stage, changed with the arrow keys.".to_string(),
                                // Written directly in `src/embedded/component_docs/cdrmx-presentation-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.1,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("presentation",
                                     "<CDRMXPresentation>\n<CDRMXSlide center>\n# #{Title}\n</CDRMXSlide>\n<CDRMXSlide>\n## #{Point}\n\n#{}\n</CDRMXSlide>\n</CDRMXPresentation>")
             .with_detail("A slideshow with a title slide"),
         ComponentSnippet::component("presentation-rules", "<CDRMXPresentation>\n# #{Title}\n\n---\n\n## #{Point}\n#{}\n</CDRMXPresentation>")
             .with_detail("A slideshow split at each ---")]
}
