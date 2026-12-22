use askama::Template;

/// Template (HTML). Askama escapes every value.
///
/// ```askama
/// <cdrm-network class="{{ classes }}" href="{{ href }}" strategies="{{ strategies }}" zoom="{{ zoom }}" theme="{{ theme }}"></cdrm-network>
/// ```
#[derive(Template)]
#[template(ext = "html", in_doc = true)]
pub struct NetworkHtmlTemplate {
    pub classes: String,
    pub href: String,
    /// Strategy names separated by spaces.
    pub strategies: String,
    /// How close the network starts. 1 fits all of it.
    pub zoom: f64,
    /// The CSS colors for each mode, as JSON: `{"light": […], "dark": […]}`.
    pub theme: String,
}
