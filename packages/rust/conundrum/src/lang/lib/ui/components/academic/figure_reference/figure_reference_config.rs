use crate::lang::lib::ui::components::{
    academic::figure_reference::figure_reference_model::FigureReference,
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The in-content documentation for the `FigRef` component.
const FIG_REF_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/figure-reference-full.mdx");
const FIG_REF_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/figure-reference-short.mdx");

/// ## Figure reference config
///
/// The [`ComponentConfig`] for [`FigureReference`]: its registry key, kind and documentation.
pub fn figure_reference_component_config() -> ComponentConfig {
    ComponentConfig { name: FigureReference::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: FIG_REF_DOCS_FULL.to_string(),
                                            short: FIG_REF_DOCS_SHORT.to_string() } }
}
