use askama::Template;

/// Template (HTML). Askama escapes every value.
///
/// The text inside is for a page that doesn't define the element, like an exported note.
///
/// ```askama
/// <cdrm-kanban-{{ kind }} class="{{ classes }}" href="{{ href }}" reference="{{ reference }}">{{ label }}</cdrm-kanban-{{ kind }}>
/// ```
#[derive(Template)]
#[template(ext = "html", in_doc = true)]
pub struct KanbanHtmlTemplate {
    /// `board`, `list` or `card`.
    pub kind: String,
    pub classes: String,
    pub href: String,
    /// The id the note refers to it by.
    pub reference: String,
    pub label: String,
}
