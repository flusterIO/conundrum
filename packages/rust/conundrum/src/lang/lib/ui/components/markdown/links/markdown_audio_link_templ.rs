use conundrum_macros::RenderedChildren;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lang::lib::ui::ui_types::children::Children,
    parsers::markdown::links::audio_timestamp::AudioTimestampLink,
};

/// A moment in an audio recording, `[text](audio:xyz@0:30)`, played by the host app.
///
/// ```askama
/// <cdrm-audio-link><a href="{{ link }}">{{ children | safe }}</a></cdrm-audio-link>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, RenderedChildren)]
#[template(ext = "html", in_doc = true)]
pub struct MarkdownAudioLink {
    pub link: AudioTimestampLink,
    pub children: Children,
}
