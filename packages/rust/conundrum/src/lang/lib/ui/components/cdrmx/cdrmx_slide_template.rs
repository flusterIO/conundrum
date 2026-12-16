use crate::output::html::dom::dom_id::DOMId;

/// One slide: a `<cdrmx-slide>` holding the slide's rendered content. The web component styles
/// it in its shadow DOM, so the template carries no classes of its own.
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone, askama::Template)]
#[template(ext = "html", escape = "none", path = "web_components/cdrmx/cdrmx_slide.html")]
pub struct CDRMXSlideHTMLTemplate {
    pub id: DOMId,
    /// From [`CDRMXSlideOptions::html_attributes`](crate::cdrmx::cdrmx_slide_options::CDRMXSlideOptions::html_attributes).
    #[serde(default = "String::new")]
    pub attributes: String,
    #[serde(default = "String::new")]
    pub children: String,
    /// The slide's zero based position in its presentation.
    pub slide_index: u32,
}
