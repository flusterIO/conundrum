use crate::lang::lib::ui::components::{
    academic::plotting::two_d::quiver_plot::quiver_plot::QuiverPlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `QuiverPlot` component.
const QUIVER_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/quiver-plot-full.mdx");
const QUIVER_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/quiver-plot-short.mdx");

/// ## QuiverPlot config
///
/// The [`ComponentConfig`] for [`QuiverPlot`]: its registry key, kind and documentation.
pub fn quiver_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: QuiverPlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: QUIVER_PLOT_DOCS_FULL.to_string(),
                                            short: QUIVER_PLOT_DOCS_SHORT.to_string() } }
}
