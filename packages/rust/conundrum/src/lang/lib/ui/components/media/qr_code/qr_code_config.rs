use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    media::qr_code::qr_code_component::QrCodeComponent,
};

const QR_CODE_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/qr-code-full.mdx");
const QR_CODE_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/qr-code-short.mdx");

/// ## QRCode config
///
/// The [`ComponentConfig`] for [`QrCodeComponent`]: its registry key, kind and documentation.
pub fn qr_code_component_config() -> ComponentConfig {
    ComponentConfig { name: QrCodeComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: QR_CODE_DOCS_FULL.to_string(),
                                            short: QR_CODE_DOCS_SHORT.to_string() } }
}
