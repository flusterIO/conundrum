use crate::lang::lib::ui::components::{
    academic::plotting::three_d::volume_plot::volume_plot::VolumePlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `VolumePlot` component.
const VOLUME_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/volume-plot-full.mdx");
const VOLUME_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/volume-plot-short.mdx");

/// ## VolumePlot config
///
/// The [`ComponentConfig`] for [`VolumePlot`]: its registry key, kind and documentation.
pub fn volume_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: VolumePlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: VOLUME_PLOT_DOCS_FULL.to_string(),
                                            short: VOLUME_PLOT_DOCS_SHORT.to_string() } }
}
