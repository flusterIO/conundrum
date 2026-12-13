use crate::{cdrmx::cdrmx_slide_options::CDRMXSlideOptions, output::html::dom::dom_id::DOMId};

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone, askama::Template)]
#[template(
    ext = "html",
    escape = "none",
    path = "web_components/cdrmx/cdrmx_slide.html"
)]
pub struct CDRMXSlideHTMLTemplate {
    pub id: DOMId,
    #[serde(default = "Default::default")]
    pub options: CDRMXSlideOptions,
    #[serde(default = "String::new")]
    pub children: String,
    pub slide_index: u32,
}
