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
    EmbeddableComponentConfig { id: EmbeddableComponentId::Table,
                                names: vec![EmbeddableComponentName::Table],
                                categories: vec![ComponentCategory::Layout],
                                description: "An interactive table from CSV: sort by any column and filter the rows.".to_string(),
                                // Written directly in `src/embedded/component_docs/table-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.3,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("table", "<Table>\n#{name,value}\n</Table>"),
         ComponentSnippet::component("table-data", "<Table data=\"#{dataset}\" />")
             .with_detail("A table of a dataset"),
         ComponentSnippet::component("table-data-rows", "<Table data=\"#{dataset}\" rows={#{50}} />")
             .with_detail("The first rows of a dataset"),
         ComponentSnippet::component("table-data-columns", "<Table data=\"#{dataset}\" columns=\"#{name, value}\" />")
             .with_detail("Only some columns of a dataset")]
}
