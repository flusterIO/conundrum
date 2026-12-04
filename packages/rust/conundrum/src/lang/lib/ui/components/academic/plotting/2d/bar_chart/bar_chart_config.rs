use crate::lang::lib::ui::components::{
    academic::plotting::two_d::bar_chart::bar_chart::BarChart,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `BarChart` component.
const BAR_CHART_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/bar-chart-full.mdx");
const BAR_CHART_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/bar-chart-short.mdx");

/// ## BarChart config
///
/// The [`ComponentConfig`] for [`BarChart`]: its registry key, kind and documentation.
pub fn bar_chart_component_config() -> ComponentConfig {
    ComponentConfig { name: BarChart::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: BAR_CHART_DOCS_FULL.to_string(),
                                            short: BAR_CHART_DOCS_SHORT.to_string() } }
}
