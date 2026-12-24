use crate::lang::lib::ui::components::{
    academic::plotting::two_d::distribution_plot::distribution_plot::DistributionPlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `DistributionPlot` component.
const DISTRIBUTION_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/distribution-plot-full.mdx");
const DISTRIBUTION_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/distribution-plot-short.mdx");

/// ## DistributionPlot config
///
/// The [`ComponentConfig`] for [`DistributionPlot`]: its registry key, kind and documentation.
pub fn distribution_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: DistributionPlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: DISTRIBUTION_PLOT_DOCS_FULL.to_string(),
                                            short: DISTRIBUTION_PLOT_DOCS_SHORT.to_string() } }
}
