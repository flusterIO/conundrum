use std::fmt::Display;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::{Parser, combinator::opt, stream::Stream, token::{literal, take_while}};

use crate::{
    lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    parsers::{
        markdown::links::{audio_timestamp::is_media_id_char, link_destination::LinkDestination},
        parser_components::consume_white_space::consume_linear_space,
        parsers_shared::timestamp::{Timestamp, timestamp},
    },
};

/// ## Video link
///
/// A link to a video, and optionally a moment in it: `[the color change](video:titration@1:20)`
/// plays the video with the id `titration` (as in `<Video id="titration" />`) from 1 minute 20
/// seconds. Without a time, `[the demo](video:titration)` plays it from the start. The same syntax
/// as [`AudioTimestampLink`](super::audio_timestamp::AudioTimestampLink), with `video:`.
///
/// Ids are letters, digits, `-` and `_`. Times are `m:ss` or `h:mm:ss`.
///
/// When the note embeds the video (a `Video` component, or a `Youtube` component with that
/// `id`), the link seeks it and plays it in place (an inline `onclick`, see
/// [`VideoTimestampLink::onclick`]: hosts insert note HTML without running `<script>` elements). Otherwise the click follows the `href`, written back out as
/// `video:<id>@<time>`, and the host app plays it (Fluster opens its video player).
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct VideoTimestampLink {
    /// The video's id.
    pub id: String,
    /// Where to start playing. `None` plays from the start.
    pub time: Option<Timestamp>,
}

impl Display for VideoTimestampLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.time {
            Some(time) => write!(f, "video:{}@{}", self.id, time.clock()),
            None => write!(f, "video:{}", self.id),
        }
    }
}

impl VideoTimestampLink {
    /// The link's inline click handler, which plays the video in the note instead of following
    /// the link:
    /// - a `Video` component's `<video>` (`<figure data-cdrm-video="<id>">`) is sought, scrolled to
    ///   and played;
    /// - a `Youtube` component with this `id` (`data-video-id`) is sent `seekTo` and `playVideo`
    ///   through the YouTube player API (its embed URL has `enablejsapi=1`).
    ///
    /// Does nothing, so the link is followed, when the note has neither. Safe inside a
    /// double-quoted attribute: ids are letters, digits, `-` and `_`.
    pub fn onclick(&self) -> String {
        let seconds = self.time.as_ref().map(|t| t.total_seconds()).unwrap_or(0);
        format!(concat!("const v=document.querySelector('[data-cdrm-video=&quot;{id}&quot;] video');",
                        "if(v){{event.preventDefault();v.currentTime={s};",
                        "v.scrollIntoView({{block:'center',behavior:'smooth'}});v.play().catch(()=>{{}});return;}}",
                        "const y=document.querySelector('[data-video-id=&quot;{id}&quot;] iframe');",
                        "if(y&&y.contentWindow){{event.preventDefault();",
                        "y.scrollIntoView({{block:'center',behavior:'smooth'}});",
                        "const c=(f,a)=>y.contentWindow.postMessage(JSON.stringify({{event:'command',func:f,args:a}}),'*');",
                        "c('seekTo',[{s},true]);c('playVideo',[]);}}"),
                id = self.id,
                s = seconds)
    }
}

/// Matches the content inside the link, not the entire link.
/// It matches `[](<THIS PART HERE ONLY)>`: `video:<id>` or `video:<id>@<time>`, then `)`.
pub fn video_timestamp_link_target(input: &mut ConundrumInput) -> ConundrumModalResult<LinkDestination> {
    let start = input.input.checkpoint();
    literal("video:").void().parse_next(input).inspect_err(|_| {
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
    Ok(LinkDestination::Video(VideoTimestampLink { id: id.to_string(),
                                                               time }))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        lang::runtime::traits::{
            html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
        },
        parsers::{markdown::links::markdown_link_target::MarkdownLinkTarget, parser_trait::ConundrumParser},
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    use crate::lang::lib::ui::components::markdown::links::markdown_video_link_templ::MarkdownVideoLink;


    fn link(source: &str) -> MarkdownLinkTarget {
        let mut wrapped = wrap_test_conundrum_content(source);
        MarkdownLinkTarget::parse_input_string(&mut wrapped).expect("Parses the link.")
    }

    #[test]
    fn video_link_with_a_time() {
        match link("[the color change](video:titration@1:20)") {
            MarkdownLinkTarget::VideoTimestamp(MarkdownVideoLink { link, .. }) => {
                assert_eq!(link.id, "titration");
                assert_eq!(link.time.as_ref().map(|t| t.total_seconds()), Some(80));
                assert_eq!(link.to_string(), "video:titration@1:20");
            }
            other => panic!("Expected a video link, got {:?}", other),
        }
    }

    #[test]
    fn video_link_with_hours_and_without_a_time() {
        match link("[later](video:seminar_2@1:02:03)") {
            MarkdownLinkTarget::VideoTimestamp(MarkdownVideoLink { link, .. }) => {
                assert_eq!(link.time.as_ref().map(|t| t.total_seconds()), Some(3723));
            }
            other => panic!("Expected a video link, got {:?}", other),
        }
        match link("[the demo](video:titration)") {
            MarkdownLinkTarget::VideoTimestamp(MarkdownVideoLink { link, .. }) => {
                assert!(link.time.is_none());
                assert_eq!(link.to_string(), "video:titration");
            }
            other => panic!("Expected a video link, got {:?}", other),
        }
    }

    #[test]
    fn seeks_the_embedded_video_in_html() {
        let state = wrap_test_conundrum_content("").state;
        let html = link("[the color change](video:titration@1:20)").to_html_js_component(Arc::clone(&state))
                                                                     .expect("Renders the link.");
        assert!(html.contains(r#"href="video:titration@1:20""#), "{}", html);
        assert!(html.contains("onclick=\""), "{}", html);
        assert!(html.contains("[data-cdrm-video=&quot;titration&quot;] video"), "{}", html);
        assert!(html.contains("v.currentTime=80;"), "{}", html);
        assert!(!html.contains("\"titration\""), "{}", html);

        let markdown = link("[the color change](video:titration@1:20)").to_markdown(state).expect("Writes Markdown.");
        assert_eq!(markdown, "[the color change](video:titration@1:20)");
    }
}
