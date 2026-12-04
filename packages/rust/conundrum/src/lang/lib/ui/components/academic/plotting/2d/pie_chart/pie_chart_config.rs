use crate::lang::lib::ui::components::{
    academic::plotting::two_d::pie_chart::pie_chart::PieChart,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `PieChart` component.
const PIE_CHART_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/pie-chart-full.mdx");
const PIE_CHART_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/pie-chart-short.mdx");

/// ## PieChart config
///
/// The [`ComponentConfig`] for [`PieChart`]: its registry key, kind and documentation.
pub fn pie_chart_component_config() -> ComponentConfig {
    ComponentConfig { name: PieChart::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: PIE_CHART_DOCS_FULL.to_string(),
                                            short: PIE_CHART_DOCS_SHORT.to_string() } }
}
