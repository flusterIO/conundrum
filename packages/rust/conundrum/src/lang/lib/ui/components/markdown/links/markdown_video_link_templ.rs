use conundrum_macros::RenderedChildren;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lang::lib::ui::ui_types::children::Children,
    parsers::markdown::links::video_timestamp::VideoTimestampLink,
};

/// A moment in a video, `[text](video:xyz@0:30)`: played in the note when it embeds the video
/// (see [`VideoTimestampLink::onclick`]), otherwise by the host app.
///
/// ```askama
/// <cdrm-video-link><a href="{{ link }}" onclick="{{ link.onclick() | safe }}">{{ children | safe }}</a></cdrm-video-link>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, RenderedChildren)]
#[template(ext = "html", in_doc = true)]
pub struct MarkdownVideoLink {
    pub link: VideoTimestampLink,
    pub children: Children,
}
