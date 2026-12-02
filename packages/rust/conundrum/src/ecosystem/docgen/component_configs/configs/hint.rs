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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Hint,
                                names: vec![EmbeddableComponentName::Hint],
                                categories: vec![ComponentCategory::Attention],
                                description: "Add some subtle, colored text to draw attention to smaller content.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/hint/embeddable_hint_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 2.0,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    let mut items = vec![ComponentSnippet::component("hint", "<Hint>\n#{content}\n</Hint>#{}")];
    for emphasis in Emphasis::iter() {
        items.push(ComponentSnippet::component(format!("hint-{}", emphasis),
                                               format!("<Hint {}>\n#{{content}}\n</Hint>#{{}}", emphasis))
                   .with_emphasis(emphasis));
    }
    items
}
