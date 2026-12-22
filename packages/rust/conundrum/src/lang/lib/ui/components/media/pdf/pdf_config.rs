use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    media::pdf::pdf_component::PdfComponent,
};

/// The in-content documentation for the `PDF` component, kept next to every other embedded
/// component doc so that `PDF?` and `PDF??` show exactly the same text the AI tooling sees.
const PDF_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/pdf-full.mdx");
const PDF_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/pdf-short.mdx");

/// ## PDF config
///
/// The [`ComponentConfig`] for [`PdfComponent`]: its registry key, kind and documentation.
pub fn pdf_component_config() -> ComponentConfig {
    ComponentConfig { name: PdfComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: PDF_DOCS_FULL.to_string(),
                                            short: PDF_DOCS_SHORT.to_string() } }
}
