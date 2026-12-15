use conundrum_macros::RenderedChildren;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{lang::lib::ui::ui_types::children::Children, output::html::dom::dom_id::DOMId};

/// A link to a slide of a presentation in the note: `[text](slide:xyz)`.
///
/// ```askama
/// <cdrmx-slide-link><a href="#{{ slide_id }}">{{ children | safe }}</a></cdrmx-slide-link>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, RenderedChildren)]
#[template(ext = "html", in_doc = true)]
pub struct MarkdownSlideLink {
    pub slide_id: DOMId,
    pub children: Children,
}
