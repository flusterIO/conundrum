use crate::lang::lib::ui::components::{
    academic::plotting::two_d::carpet_contour_plot::carpet_contour_plot::CarpetContourPlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `CarpetContourPlot` component.
const CARPET_CONTOUR_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/carpet-contour-plot-full.mdx");
const CARPET_CONTOUR_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/carpet-contour-plot-short.mdx");

/// ## CarpetContourPlot config
///
/// The [`ComponentConfig`] for [`CarpetContourPlot`]: its registry key, kind and documentation.
pub fn carpet_contour_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: CarpetContourPlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: CARPET_CONTOUR_PLOT_DOCS_FULL.to_string(),
                                            short: CARPET_CONTOUR_PLOT_DOCS_SHORT.to_string() } }
}
