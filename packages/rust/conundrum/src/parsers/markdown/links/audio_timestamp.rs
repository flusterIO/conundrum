use std::fmt::Display;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::{Parser, combinator::opt, stream::Stream, token::{literal, take_while}};

use crate::{
    lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    parsers::{
        markdown::links::link_destination::LinkDestination,
        parser_components::consume_white_space::consume_linear_space,
        parsers_shared::timestamp::{Timestamp, timestamp},
    },
};

/// ## Audio link
///
/// A link to an audio recording, and optionally a moment in it: `[the proof](audio:lecture4@12:30)`
/// plays the recording named `lecture4` (its `id`, as in `<Audio id="lecture4" />`) from 12
/// minutes 30 seconds. Without a time, `[lecture](audio:lecture4)` plays it from the start.
///
/// Ids are letters, digits, `-` and `_`. Times are `m:ss` or `h:mm:ss`. The host app plays the
/// recording: the link's `href` is written back out as `audio:<id>@<time>`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct AudioTimestampLink {
    /// The recording's id.
    pub id: String,
    /// Where to start playing. `None` plays from the start.
    pub time: Option<Timestamp>,
}

impl Display for AudioTimestampLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.time {
            Some(time) => write!(f, "audio:{}@{}", self.id, time.clock()),
            None => write!(f, "audio:{}", self.id),
        }
    }
}

/// True for a character allowed in an audio, video or asset id.
pub fn is_media_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// Matches the content inside the link, not the entire link.
/// It matches `[](<THIS PART HERE ONLY)>`: `audio:<id>` or `audio:<id>@<time>`, then `)`.
pub fn audio_timestamp_link_target(input: &mut ConundrumInput) -> ConundrumModalResult<LinkDestination> {
    let start = input.input.checkpoint();
    literal("audio:").void().parse_next(input).inspect_err(|_| {
                                                   input.input.reset(&start);
                                               })?;
    let id = take_while(1.., is_media_id_char).parse_next(input).inspect_err(|_| {
                                                                       input.input.reset(&start);
                                                                   })?;
    let time = opt(('@', timestamp).map(|(_, t)| t)).parse_next(input).inspect_err(|_| {
                                                                            input.input.reset(&start);
                                                                        })?;
    consume_linear_space(0..).parse_next(input).inspect_err(|_| {
                                                    input.input.reset(&start);
                                                })?;
    ')'.parse_next(input).inspect_err(|_| {
                              input.input.reset(&start);
                          })?;
    Ok(LinkDestination::Audio(AudioTimestampLink { id: id.to_string(),
                                                               time }))
}

#[cfg(test)]
mod tests {
    use crate::{
        parsers::{markdown::links::markdown_link_target::MarkdownLinkTarget, parser_trait::ConundrumParser},
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    use crate::lang::lib::ui::components::markdown::links::markdown_audio_link_templ::MarkdownAudioLink;


    fn target(link: &str) -> MarkdownLinkTarget {
        let mut wrapped = wrap_test_conundrum_content(link);
        MarkdownLinkTarget::parse_input_string(&mut wrapped).expect("Parses the link.")
    }

    #[test]
    fn audio_link_with_a_time() {
        match target("[the proof](audio:lecture-4@12:30)") {
            MarkdownLinkTarget::AudioTimestamp(MarkdownAudioLink { link, .. }) => {
                assert_eq!(link.id, "lecture-4");
                assert_eq!(link.time.as_ref().map(|t| t.total_seconds()), Some(750));
                assert_eq!(link.to_string(), "audio:lecture-4@12:30");
            }
            other => panic!("Expected an audio link, got {:?}", other),
        }
    }

    #[test]
    fn audio_link_with_hours() {
        match target("[later](audio:seminar_2@1:02:03)") {
            MarkdownLinkTarget::AudioTimestamp(MarkdownAudioLink { link, .. }) => {
                assert_eq!(link.time.as_ref().map(|t| t.total_seconds()), Some(3723));
                assert_eq!(link.to_string(), "audio:seminar_2@1:02:03");
            }
            other => panic!("Expected an audio link, got {:?}", other),
        }
    }

    #[test]
    fn audio_link_without_a_time() {
        match target("[lecture](audio:lecture4)") {
            MarkdownLinkTarget::AudioTimestamp(MarkdownAudioLink { link, .. }) => {
                assert_eq!(link.id, "lecture4");
                assert!(link.time.is_none());
                assert_eq!(link.to_string(), "audio:lecture4");
            }
            other => panic!("Expected an audio link, got {:?}", other),
        }
    }
}
