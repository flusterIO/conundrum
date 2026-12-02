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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Emoji,
                                names: vec![EmbeddableComponentName::Emoji],
                                categories: vec![ComponentCategory::Attention],
                                description: "Embed emoji's either with the standard `:smile:` notation or with the sizable Emoji component.".to_string(),
                                docs_path: "docs/in_content_docs/emoji-docs.mdx".to_string(),
                                is_inline: true,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("emoji", "<Emoji name=\"#{smile}\" />")]
}
