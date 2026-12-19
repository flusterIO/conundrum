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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Admonition,
                                names: vec![EmbeddableComponentName::Admonition],
                                categories: vec![ComponentCategory::Layout, ComponentCategory::Attention],
                                description: "A card with a colored header that can be optionally foldable. Used to draw attention to important content.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/admonition/admonition_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 1.0,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    let mut items =
        vec![ComponentSnippet::component("admonition", "<Admonition title=\"#{Admonition Title}\">\n\n#{body}\n\n</Admonition>")
             .with_detail("An admonition that is not foldable."),
             ComponentSnippet::component("admonition-sidebar", "<Admonition title=\"#{Admonition Title}\" sidebar right>\n\n#{body}\n\n</Admonition>")
             .with_detail("An admonition that aligns to the side on wide viewports."),
             ComponentSnippet::component("admonition-foldable", "<Admonition title=\"#{Admonition Title}\" foldable>\n\n#{body}\n\n</Admonition>")
             .with_detail("An admonition that is foldable."),
             ComponentSnippet::component("admonition-folded", "<Admonition title=\"#{Admonition Title}\" foldable folded>\n\n#{body}\n\n</Admonition>")
             .with_detail("An admonition that is foldable and starts in a folded state."),
             ComponentSnippet::component("admonition-icon", "<Admonition title=\"#{Admonition Title}\" icon=\"#{rocket}\">\n\n#{body}\n\n</Admonition>")
             .with_detail("An admonition with its own icon. Search all icons with `Icon??`.")];
    for emphasis in Emphasis::iter() {
        items.push(ComponentSnippet::component(format!("admonition-{}", emphasis),
                                               format!("<Admonition title=\"#{{Admonition Title}}\" foldable {}>\n\n#{{body}}\n\n</Admonition>", emphasis))
                   .with_detail(format!("A foldable Admonition of the {} variant.", emphasis))
                   .with_emphasis(emphasis));
    }
    items
}
