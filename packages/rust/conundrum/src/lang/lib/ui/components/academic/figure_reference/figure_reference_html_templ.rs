use askama::Template;

/// ## Template (HTML)
///
/// ```askama
/// <a class="cdrm-fig-ref no-underline" href="#{{target}}">{{idx}}</a>
/// ```
#[derive(Template)]
#[template(ext = "html", in_doc = true)]
pub struct FigureRefHtmlTempl {
    /// The ***ONE*** based index to be displayed to the user.
    pub idx: u32,
    /// The DOM id of the figure.
    pub target: String,
}
