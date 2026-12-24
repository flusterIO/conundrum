use crate::lang::lib::ui::components::{
    academic::plotting::two_d::polar_plot::polar_plot::PolarPlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `PolarPlot` component.
const POLAR_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/polar-plot-full.mdx");
const POLAR_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/polar-plot-short.mdx");

/// ## PolarPlot config
///
/// The [`ComponentConfig`] for [`PolarPlot`]: its registry key, kind and documentation.
pub fn polar_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: PolarPlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: POLAR_PLOT_DOCS_FULL.to_string(),
                                            short: POLAR_PLOT_DOCS_SHORT.to_string() } }
}
