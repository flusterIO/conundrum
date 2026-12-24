use crate::lang::lib::ui::components::{
    academic::plotting::three_d::vector_field_plot::vector_field_plot::VectorFieldPlot,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `VectorFieldPlot` component.
const VECTOR_FIELD_PLOT_DOCS_FULL: &str = include_str!("../../../../../../../../embedded/component_docs/vector-field-plot-full.mdx");
const VECTOR_FIELD_PLOT_DOCS_SHORT: &str = include_str!("../../../../../../../../embedded/component_docs/vector-field-plot-short.mdx");

/// ## VectorFieldPlot config
///
/// The [`ComponentConfig`] for [`VectorFieldPlot`]: its registry key, kind and documentation.
pub fn vector_field_plot_component_config() -> ComponentConfig {
    ComponentConfig { name: VectorFieldPlot::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: VECTOR_FIELD_PLOT_DOCS_FULL.to_string(),
                                            short: VECTOR_FIELD_PLOT_DOCS_SHORT.to_string() } }
}
