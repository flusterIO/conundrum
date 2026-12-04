use crate::lang::lib::ui::components::{
    academic::plotting::two_d::line_plot::line_plot::LinePlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `LinePlot` component (`Plot` shows the same docs).
const LINE_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/line-plot-full.mdx");
const LINE_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/line-plot-short.mdx");

/// ## LinePlot config
///
/// The [`ComponentConfig`] for [`LinePlot`]: its registry key, kind and documentation.
pub fn line_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: LinePlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: LINE_PLOT_DOCS_FULL.to_string(),
                                            short: LINE_PLOT_DOCS_SHORT.to_string() } }
}
