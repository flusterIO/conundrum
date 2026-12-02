use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet,
        embeddable_component_config::EmbeddableComponentConfig,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
};

/// `count` `Tab` items as snippet text, as `getTabsString` builds them in
/// TypeScript.
pub(super) fn tabs_string(count: usize) -> String {
    (0..count).map(|i| {
                  let label_suffix = if i == 0 { String::new() } else { format!(" {}", i + 1) };
                  format!("    <Tab label=\"#{{Tab Label{}}}\">\n        #{{Content {}}}\n    </Tab>", label_suffix, i + 1)
              })
              .collect::<Vec<_>>()
              .join("\n")
}

pub fn config() -> EmbeddableComponentConfig {
    EmbeddableComponentConfig { id: EmbeddableComponentId::Tabs,
                                names: vec![EmbeddableComponentName::Tabs],
                                categories: vec![ComponentCategory::Layout],
                                description: "Create a set of interchangable tabs.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/tabs/tab_group_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.8,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    (1..=5).map(|count| ComponentSnippet::component(format!("tabs-{}", count), format!("<Tabs> \n{}\n</Tabs>", tabs_string(count))))
           .collect()
}
