use crate::lang::lib::ui::components::{
    academic::plotting::three_d::surface_plot::surface_plot::SurfacePlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `SurfacePlot` component.
const SURFACE_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/surface-plot-full.mdx");
const SURFACE_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/surface-plot-short.mdx");

/// ## SurfacePlot config
///
/// The [`ComponentConfig`] for [`SurfacePlot`]: its registry key, kind and documentation.
pub fn surface_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: SurfacePlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: SURFACE_PLOT_DOCS_FULL.to_string(),
                                            short: SURFACE_PLOT_DOCS_SHORT.to_string() } }
}
