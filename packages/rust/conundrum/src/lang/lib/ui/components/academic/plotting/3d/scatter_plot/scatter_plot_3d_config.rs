use crate::lang::lib::ui::components::{
    academic::plotting::three_d::scatter_plot::scatter_plot_3d::ScatterPlot3d,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `ScatterPlot3D` component.
const SCATTER_PLOT_3D_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/scatter-plot-3d-full.mdx");
const SCATTER_PLOT_3D_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/scatter-plot-3d-short.mdx");

/// ## ScatterPlot3D config
///
/// The [`ComponentConfig`] for [`ScatterPlot3D`]: its registry key, kind and documentation.
pub fn scatter_plot_3d_component_config() -> ComponentConfig {
    ComponentConfig { name: ScatterPlot3d::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: SCATTER_PLOT_3D_DOCS_FULL.to_string(),
                                            short: SCATTER_PLOT_3D_DOCS_SHORT.to_string() } }
}
