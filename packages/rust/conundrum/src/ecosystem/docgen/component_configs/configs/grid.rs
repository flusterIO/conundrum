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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Grid,
                                names: vec![EmbeddableComponentName::Grid],
                                categories: vec![ComponentCategory::Layout],
                                description: "A responsive grid that allows for making sure your notes align well on any screen size.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/grid/grid_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.6,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("grid-container", "<Grid none={#{1}} medium={#{2}} large={#{3}} full={#{4}}>\n\n#{Body}\n\n</Grid>")]
}
