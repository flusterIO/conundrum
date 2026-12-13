use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::{conundrum_input::ArcState, html_js_component_result::HtmlJsComponentResult},
    },
    output::html::dom::dom_id::DOMId,
    parsers::markdown::links::{
        audio_timestamp::AudioTimestampLink, cdrmx_slide_link::CDRMXSlideLinkElement,
        video_timestamp::VideoTimestampLink,
    },
};

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "tag", content = "content")]
pub enum MarkdownLinkTarget {
    /// Any generic url that is not handled internally by the conundrum
    /// framework.
    Url(String),
    /// This currently only supports linking to id's on the same page.
    DomId(DOMId),
    NoteId(String),
    CDRMXSlide(CDRMXSlideLinkElement),
    /// `audio:<id>@<time>`: a moment in an audio recording, played by the host app.
    AudioTimestamp(AudioTimestampLink),
    /// `video:<id>@<time>`: a moment in a video, played in the note when it embeds the video,
    /// otherwise by the host app.
    VideoTimestamp(VideoTimestampLink),
}

impl HtmlJsComponentResult for MarkdownLinkTarget {
    fn to_html_js_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        match self {
            Self::Url(u) => Ok(u.clone()),
            Self::NoteId(n) => Ok(n.clone()),
            Self::VideoTimestamp(v) => Ok(v.to_string()),
            Self::AudioTimestamp(a) => Ok(a.to_string()),
            Self::CDRMXSlide(x) => Ok(x.to_string()),
            Self::DomId(d) => {
                if d.0.starts_with("#") {
                    Ok(d.0.clone())
                } else {
                    Ok(format!("#{}", d.0))
                }
            }
        }
    }
}

impl MarkdownLinkTarget {
    /// Attributes the link's `<a>` gets besides its `href`, each with a leading space: a video
    /// link's click handler (see [`VideoTimestampLink::onclick`]). Empty for other links.
    pub fn html_link_attributes(&self) -> String {
        match self {
            Self::VideoTimestamp(v) => format!(r#" onclick="{}""#, v.onclick()),
            _ => String::new(),
        }
    }
}

impl PartialEq<&str> for MarkdownLinkTarget {
    fn eq(&self, other: &&str) -> bool {
        match self {
            Self::Url(u) => u.as_str() == *other,
            Self::DomId(i) => i.0.as_str() == *other,
            Self::NoteId(i) => i.as_str() == *other,
            Self::AudioTimestamp(a) => a.to_string().as_str() == *other,
            Self::VideoTimestamp(v) => v.to_string().as_str() == *other,
            Self::CDRMXSlide(x) => x.to_string().as_str() == *other,
        }
    }
}
