use winnow::{Parser, combinator::alt};

use crate::{
    lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    output::html::dom::dom_id::DOMId,
    parsers::markdown::links::{
        audio_timestamp::{AudioTimestampLink, audio_timestamp_link_target},
        cdrmx_slide_link::link_to_cdrmx_slide,
        general_link_target::general_link_target,
        link_by_dom_id::link_by_dom_id_target,
        note_link_target::note_link_target,
        video_timestamp::{VideoTimestampLink, video_timestamp_link_target},
    },
};

/// What sits between a link's parentheses, before it is joined with the link's text into a
/// [`MarkdownLinkTarget`](super::markdown_link_target::MarkdownLinkTarget).
#[derive(Debug, Clone)]
pub enum LinkDestination {
    Url(String),
    DomId(DOMId),
    Note { note_id: String, dom_id: Option<DOMId> },
    Slide(DOMId),
    Audio(AudioTimestampLink),
    Video(VideoTimestampLink),
}

/// Parses a link's destination and its closing `)`. Anything that isn't one of Conundrum's own
/// schemes is a general URL.
pub fn link_destination(input: &mut ConundrumInput) -> ConundrumModalResult<LinkDestination> {
    alt((link_by_dom_id_target,
         audio_timestamp_link_target,
         video_timestamp_link_target,
         link_to_cdrmx_slide,
         note_link_target,
         general_link_target)).parse_next(input)
}
