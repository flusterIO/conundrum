use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    computation::template::template_component::TemplateComponent,
};

const TEMPLATE_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/template-full.mdx");
const TEMPLATE_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/template-short.mdx");

/// The [`ComponentConfig`] for [`TemplateComponent`]: its registry key, kind and documentation.
pub fn template_component_config() -> ComponentConfig {
    ComponentConfig { name: TemplateComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: TEMPLATE_DOCS_FULL.to_string(),
                                            short: TEMPLATE_DOCS_SHORT.to_string() } }
}
