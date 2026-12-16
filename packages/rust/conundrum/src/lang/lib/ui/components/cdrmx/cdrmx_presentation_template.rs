use crate::output::html::dom::dom_id::DOMId;

/// A presentation: a `<cdrmx-presentation class="cdrmx-presentation">` holding its rendered
/// slides. The web component styles itself in its shadow DOM; the `cdrmx-presentation` class is
/// what `cdrmx_presentation.scss` scopes the slides' content to, so components can be sized for a
/// slide without changing anywhere else.
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone, askama::Template)]
#[template(ext = "html", escape = "none", path = "web_components/cdrmx/cdrmx_presentation.html")]
pub struct CDRMXPresentationHTMLTemplate {
    pub id: DOMId,
    /// From [`CDRMXOptions::html_attributes`](crate::cdrmx::cdrmx_options::CDRMXOptions::html_attributes).
    #[serde(default = "String::new")]
    pub attributes: String,
    /// The rendered slides.
    #[serde(default = "String::new")]
    pub children: String,
    /// Shown full window, as the note's presentation, instead of inline in the note.
    pub is_presentation_mode: bool,
}
