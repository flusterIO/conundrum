use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    media::model3d::model_component::ModelComponent,
};

/// The in-content documentation for the `Model` component, kept next to every other embedded
/// component doc so that `Model?` and `Model??` show exactly the same text the AI tooling sees.
const MODEL_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/model-full.mdx");
const MODEL_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/model-short.mdx");

/// ## Model config
///
/// The [`ComponentConfig`] for [`ModelComponent`]: its registry key, kind and documentation.
pub fn model_component_config() -> ComponentConfig {
    ComponentConfig { name: ModelComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: MODEL_DOCS_FULL.to_string(),
                                            short: MODEL_DOCS_SHORT.to_string() } }
}
