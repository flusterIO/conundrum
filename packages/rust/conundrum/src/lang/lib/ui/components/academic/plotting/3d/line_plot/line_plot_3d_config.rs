use crate::lang::lib::ui::components::{
    academic::plotting::three_d::line_plot::line_plot_3d::LinePlot3d,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `LinePlot3D` component.
const LINE_PLOT_3D_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/line-plot-3d-full.mdx");
const LINE_PLOT_3D_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/line-plot-3d-short.mdx");

/// ## LinePlot3D config
///
/// The [`ComponentConfig`] for [`LinePlot3D`]: its registry key, kind and documentation.
pub fn line_plot_3d_component_config() -> ComponentConfig {
    ComponentConfig { name: LinePlot3d::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: LINE_PLOT_3D_DOCS_FULL.to_string(),
                                            short: LINE_PLOT_3D_DOCS_SHORT.to_string() } }
}
