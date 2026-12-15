use conundrum_macros::RenderedChildren;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::lang::lib::ui::ui_types::children::Children;

/// A link handled outside Conundrum: `[text](https://…)`.
///
/// ```askama
/// <cdrm-link><a href="{{ url }}">{{ children | safe }}</a></cdrm-link>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, RenderedChildren)]
#[template(ext = "html", in_doc = true)]
pub struct MarkdownUrlLink {
    pub url: String,
    pub children: Children,
}
