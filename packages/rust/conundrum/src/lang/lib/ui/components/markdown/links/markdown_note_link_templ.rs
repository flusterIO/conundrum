use conundrum_macros::RenderedChildren;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{lang::lib::ui::ui_types::children::Children, output::html::dom::dom_id::DOMId};

/// A link to another note by its user defined id: `[text](note:xyz)`, or to an element in it,
/// `[text](note:xyz#myDomId)`. It has no `href`: the click handler raises
/// `cdrm-note-id-link-click` for the host app to open the note.
///
/// ```askama
/// <cdrm-note-link><a data-note-id-referencing="{{ note_id }}"{% if let Some(d) = dom_id %} data-dom-id="{{ d }}"{% endif %} role="button" onclick="window.conundrum.handleNoteLinkClick(event)" class="cursor-pointer">{{ children | safe }}</a></cdrm-note-link>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, RenderedChildren)]
#[template(ext = "html", in_doc = true)]
pub struct MarkdownNoteLink {
    pub note_id: String,
    pub dom_id: Option<DOMId>,
    /// The link as written, for when the note opts out of note links.
    pub full_match: String,
    pub children: Children,
}
