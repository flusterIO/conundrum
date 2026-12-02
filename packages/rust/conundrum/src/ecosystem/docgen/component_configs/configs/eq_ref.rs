use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet,
        embeddable_component_config::EmbeddableComponentConfig,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
};

// Differs from TypeScript on purpose: the snippet there is missing its closing `/>`, and the
// description there says "Reference a note".
pub fn config() -> EmbeddableComponentConfig {
    EmbeddableComponentConfig { id: EmbeddableComponentId::EqRef,
                                names: vec![EmbeddableComponentName::EqRef],
                                categories: vec![ComponentCategory::SearchAndLinking],
                                description: "Reference an equation by its inline index number without worrying about the structure of your note.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/math/equation_reference/equation_reference_docs.mdx".to_string(),
                                is_inline: true,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("equation-reference", "<EqRef id=\"#{mass-equivalence}\" />")]
}
