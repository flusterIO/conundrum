use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    media::paper::paper_component::PaperComponent,
};

/// The in-content documentation for the `Paper` component, kept next to every other embedded
/// component doc so that `Paper?` and `Paper??` show exactly the same text the AI tooling sees.
const PAPER_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/paper-full.mdx");
const PAPER_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/paper-short.mdx");

/// ## Paper config
///
/// The [`ComponentConfig`] for [`PaperComponent`]: its registry key, kind and documentation.
pub fn paper_component_config() -> ComponentConfig {
    ComponentConfig { name: PaperComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: PAPER_DOCS_FULL.to_string(),
                                            short: PAPER_DOCS_SHORT.to_string() } }
}
