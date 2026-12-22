use crate::lang::lib::ui::components::{
    academic::network::network_component::NetworkComponent,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

const NETWORK_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/network-full.mdx");
const NETWORK_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/network-short.mdx");

/// The [`ComponentConfig`] for [`NetworkComponent`]: its registry key, kind and documentation.
pub fn network_component_config() -> ComponentConfig {
    ComponentConfig { name: NetworkComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: NETWORK_DOCS_FULL.to_string(),
                                            short: NETWORK_DOCS_SHORT.to_string() } }
}
