use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet,
        embeddable_component_config::EmbeddableComponentConfig,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
    lang::lib::ui::ui_types::emphasis::emphasis_model::Emphasis,
};
use strum::IntoEnumIterator;

pub fn config() -> EmbeddableComponentConfig {
    EmbeddableComponentConfig { id: EmbeddableComponentId::Hl,
                                names: vec![EmbeddableComponentName::Hl, EmbeddableComponentName::Highlight],
                                categories: vec![ComponentCategory::Attention],
                                description: "Highlight the background of text in a variety of colors.".to_string(),
                                docs_path: "docs/in_content_docs/components/highlight.mdx".to_string(),
                                is_inline: true,
                                test_quantity_scalar: 2.0,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    let mut items = vec![ComponentSnippet::component("highlight", "<Hl>#{content}</Hl>#{}")];
    for emphasis in Emphasis::iter() {
        items.push(ComponentSnippet::component(format!("highlight-{}", emphasis),
                                               format!("<Hl {}>#{{content}}</Hl>#{{}}", emphasis))
                   .with_emphasis(emphasis));
    }
    items
}
