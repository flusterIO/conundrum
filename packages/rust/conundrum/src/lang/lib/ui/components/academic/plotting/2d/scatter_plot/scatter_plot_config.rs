use crate::lang::lib::ui::components::{
    academic::plotting::two_d::scatter_plot::scatter_plot::ScatterPlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `ScatterPlot` component.
const SCATTER_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/scatter-plot-full.mdx");
const SCATTER_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/scatter-plot-short.mdx");

/// ## ScatterPlot config
///
/// The [`ComponentConfig`] for [`ScatterPlot`]: its registry key, kind and documentation.
pub fn scatter_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: ScatterPlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: SCATTER_PLOT_DOCS_FULL.to_string(),
                                            short: SCATTER_PLOT_DOCS_SHORT.to_string() } }
}
