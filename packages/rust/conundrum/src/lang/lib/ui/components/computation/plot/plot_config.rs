use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    computation::plot::plot_component::PlotComponent,
};

/// The in-content documentation for the `Plot` component, kept next to every other embedded
/// component doc so that `Plot?` and `Plot??` show exactly the same text the AI tooling sees.
const PLOT_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/plot-full.mdx");
const PLOT_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/plot-short.mdx");

/// ## Plot config
///
/// The [`ComponentConfig`] for [`PlotComponent`]: its registry key, kind and documentation.
pub fn plot_component_config() -> ComponentConfig {
    ComponentConfig { name: PlotComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: PLOT_DOCS_FULL.to_string(),
                                            short: PLOT_DOCS_SHORT.to_string() } }
}
