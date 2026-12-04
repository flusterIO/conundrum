use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    computation::logic::logic_component::LogicComponent,
};

/// The in-content documentation for the `Logic` component, kept next to every other embedded
/// component doc so that `Logic?` and `Logic??` show exactly the same text the AI tooling sees.
const LOGIC_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/logic-full.mdx");
const LOGIC_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/logic-short.mdx");

/// ## Logic config
///
/// The [`ComponentConfig`] for [`LogicComponent`]: its registry key, kind and documentation.
pub fn logic_component_config() -> ComponentConfig {
    ComponentConfig { name: LogicComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: LOGIC_DOCS_FULL.to_string(),
                                            short: LOGIC_DOCS_SHORT.to_string() } }
}
