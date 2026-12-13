use crate::{cdrmx::cdrmx_options::CDRMXOptions, output::html::dom::dom_id::DOMId};

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone, askama::Template)]
#[template(
    ext = "html",
    escape = "none",
    path = "web_components/cdrmx/cdrmx_presentation.html"
)]
pub struct CDRMXPresentationHTMLTemplate {
    pub id: DOMId,
    #[serde(default = "Default::default")]
    pub options: CDRMXOptions,
    #[serde(default = "String::new")]
    pub children: String,
    pub is_presentation_mode: bool,
}
