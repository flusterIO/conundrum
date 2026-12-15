use conundrum_macros::RenderedChildren;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{lang::lib::ui::ui_types::children::Children, output::html::dom::dom_id::DOMId};

/// A link to an element of the same note: `[text](id:xyz)`.
///
/// ```askama
/// <cdrm-link-by-dom-id><a href="#{{ dom_id }}">{{ children | safe }}</a></cdrm-link-by-dom-id>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, RenderedChildren)]
#[template(ext = "html", in_doc = true)]
pub struct MarkdownLinkByDomID {
    pub dom_id: DOMId,
    pub children: Children,
}
