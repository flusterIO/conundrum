use askama::Template;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::{
    Parser,
    error::ErrMode,
    stream::{Offset, Stream},
};

use crate::{
    lang::{
        lib::ui::{
            components::markdown::links::{
                markdown_audio_link_templ::MarkdownAudioLink,
                markdown_link_by_dom_id_templ::MarkdownLinkByDomID,
                markdown_note_link_templ::MarkdownNoteLink,
                markdown_slide_link_templ::MarkdownSlideLink,
                markdown_url_link_templ::MarkdownUrlLink,
                markdown_video_link_templ::MarkdownVideoLink,
            },
            ui_types::children::Children,
        },
        runtime::{
            parse_conundrum_string::parse_elements,
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                html_js_component_result::HtmlJsComponentResult,
                markdown_component_result::MarkdownComponentResult,
                mdx_component_result::MdxComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::{
        general::component_constants::{
            any_component_id::AnyComponentName,
            auto_inserted_component_name::AutoInsertedComponentName, parser_ids::ParserId,
        },
        html::glue::component_glue_manager::AnyComponentKey,
        output_components::output_utils::javascript_null_prop,
        parsing_result::{asset_reference_result::AssetType, note_outgoing_link_result::NoteOutgoingLinkResult},
    },
    parsers::{
        markdown::links::{
            bracketed_text::bracketed_text,
            link_destination::{LinkDestination, link_destination},
        },
        parser_trait::ConundrumParser,
    },
};

/// A `[text](destination)` link, one variant per kind of destination. Each holds the link's
/// text and renders from the template of the same name in `components/markdown/links`, matched
/// by a web component in `conundrum_ts`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "tag", content = "content")]
pub enum MarkdownLinkTarget {
    /// Any generic url that is not handled internally by the conundrum
    /// framework.
    Url(MarkdownUrlLink),
    /// `id:<id>`: an element of the same note.
    DomId(MarkdownLinkByDomID),
    /// `note:<id>` or `note:<id>#<dom id>`: another note, by its user defined id.
    NoteId(MarkdownNoteLink),
    /// `slide:<id>`: a slide of a presentation in the note.
    CDRMXSlide(MarkdownSlideLink),
    /// `audio:<id>@<time>`: a moment in an audio recording, played by the host app.
    AudioTimestamp(MarkdownAudioLink),
    /// `video:<id>@<time>`: a moment in a video, played in the note when it embeds the video,
    /// otherwise by the host app.
    VideoTimestamp(MarkdownVideoLink),
}

impl MarkdownLinkTarget {
    fn new(destination: LinkDestination, children: Children, full_match: &str) -> Self {
        match destination {
            LinkDestination::Url(url) => Self::Url(MarkdownUrlLink { url, children }),
            LinkDestination::DomId(dom_id) => {
                Self::DomId(MarkdownLinkByDomID { dom_id, children })
            }
            LinkDestination::Note { note_id, dom_id } => Self::NoteId(MarkdownNoteLink {
                note_id,
                dom_id,
                full_match: full_match.to_string(),
                children,
            }),
            LinkDestination::Slide(slide_id) => {
                Self::CDRMXSlide(MarkdownSlideLink { slide_id, children })
            }
            LinkDestination::Audio(link) => {
                Self::AudioTimestamp(MarkdownAudioLink { link, children })
            }
            LinkDestination::Video(link) => {
                Self::VideoTimestamp(MarkdownVideoLink { link, children })
            }
        }
    }

    /// What a note's links tell the host: the notes it links to, and the recordings and videos.
    fn record_in(&self, state: &ArcState) {
        match self {
            Self::AudioTimestamp(link) => {
                state.write_arc().data.add_asset(AssetType::Audio, &link.link.id);
            }
            Self::VideoTimestamp(link) => {
                state.write_arc().data.add_asset(AssetType::Video, &link.link.id);
            }
            _ => {}
        }
        if let Self::NoteId(link) = self {
            let mut state = state.write_arc();
            state.data.append_embeddable_component(&AnyComponentKey::AutoInserted(
                AutoInsertedComponentName::NoteLink,
            ));
            if !state.data.contains_outgoing_link(&link.note_id) {
                state.data.outgoing_links.push(NoteOutgoingLinkResult {
                    link_to_note_id: link.note_id.clone(),
                });
            }
        }
    }

    /// The link's text.
    pub fn children(&self) -> &Children {
        match self {
            Self::Url(l) => &l.children,
            Self::DomId(l) => &l.children,
            Self::NoteId(l) => &l.children,
            Self::CDRMXSlide(l) => &l.children,
            Self::AudioTimestamp(l) => &l.children,
            Self::VideoTimestamp(l) => &l.children,
        }
    }

    /// Where the link points, as its `href`.
    pub fn href(&self) -> String {
        match self {
            Self::Url(l) => l.url.clone(),
            Self::DomId(l) => format!("#{}", l.dom_id),
            Self::NoteId(l) => match &l.dom_id {
                Some(dom_id) => format!("note:{}#{}", l.note_id, dom_id),
                None => format!("note:{}", l.note_id),
            },
            Self::CDRMXSlide(l) => format!("#{}", l.slide_id),
            Self::AudioTimestamp(l) => l.link.to_string(),
            Self::VideoTimestamp(l) => l.link.to_string(),
        }
    }

    pub fn descriptive_name(&self) -> &str {
        match self {
            Self::Url(_) => "markdown link",
            Self::DomId(_) => "markdown link to id",
            Self::VideoTimestamp(_) => "video timestamp link",
            Self::NoteId(_) => "link to note by id",
            Self::AudioTimestamp(_) => "audio timestamp link",
            Self::CDRMXSlide(_) => "cdrmx slide link",
        }
    }
}

impl ConundrumParser<MarkdownLinkTarget> for MarkdownLinkTarget {
    fn parse_input_string<'a>(
        input: &mut ConundrumInput<'a>,
    ) -> ConundrumModalResult<MarkdownLinkTarget> {
        let start = input.input.checkpoint();
        let text = bracketed_text(input, false)?;
        if text.is_empty() {
            input.input.reset(&start);
            return Err(ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_message("A link needs text."),
            )));
        }

        '('.parse_next(input).inspect_err(|_: &ErrMode<ConundrumErrorVariant>| {
            input.input.reset(&start);
        })?;
        let destination = link_destination(input).inspect_err(|_| {
            input.input.reset(&start);
        })?;
        // Only note links may wrap their text onto another line.
        if text.contains('\n') && !matches!(destination, LinkDestination::Note { .. }) {
            input.input.reset(&start);
            return Err(ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_message("A link's text is on one line."),
            )));
        }
        let consumed = input.input.offset_from(&start);
        let after = input.input.checkpoint();
        input.input.reset(&start);
        let full_match = input.input.next_slice(consumed);
        input.input.reset(&after);

        let state = std::sync::Arc::clone(&input.state);
        let mut nested_state = ConundrumInput { input: text, state };
        let children = Children(parse_elements(&mut nested_state)?);

        let link = MarkdownLinkTarget::new(destination, children, full_match);
        link.record_in(&input.state);
        Ok(link)
    }

    fn matches_first_char(char: char) -> bool {
        char == '['
    }
}

impl HtmlJsComponentResult for MarkdownLinkTarget {
    fn to_html_js_component(&self, state: ArcState) -> ConundrumModalResult<String> {
        let rendered = match self {
            Self::Url(l) => l.to_rendered(state)?.render(),
            Self::DomId(l) => l.to_rendered(state)?.render(),
            Self::NoteId(l) => l.to_rendered(state)?.render(),
            Self::CDRMXSlide(l) => l.to_rendered(state)?.render(),
            Self::AudioTimestamp(l) => l.to_rendered(state)?.render(),
            Self::VideoTimestamp(l) => l.to_rendered(state)?.render(),
        };
        rendered.map_err(|e| {
            log::error!("Error: {:?}", e);
            ErrMode::Cut(ConundrumErrorVariant::GeneralRenderError {
                component_name: AnyComponentName::AutoInserted(
                    AutoInsertedComponentName::AutoInsertedMarkdownLink,
                ),
                error_string: format!("Failed to render a {}", self.descriptive_name()),
            })
        })
    }
}

impl MarkdownNoteLink {
    /// `<NoteLink>`, or the link as written when parsers are off or the note opts out.
    fn to_note_link_mdx(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        let opted_out = state.data.ignore_all_parsers
            || state.data.front_matter.as_ref().is_some_and(|fm| {
                fm.ignored_parsers
                    .iter()
                    .any(|x| x == &ParserId::NoteLink.to_string())
            });
        drop(state);
        if opted_out {
            return Ok(self.full_match.clone());
        }
        let dom_id = self
            .dom_id
            .as_ref()
            .map(|d| format!(" domId=\"{}\"", d))
            .unwrap_or_default();
        Ok(format!(
            "<NoteLink id=\"{}\"{}>{}</NoteLink>",
            self.note_id,
            dom_id,
            self.children.render(res)?
        ))
    }
}

impl MdxComponentResult for MarkdownLinkTarget {
    fn to_mdx_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Self::NoteId(link) = self {
            return link.to_note_link_mdx(res);
        }
        Ok(format!(
            "<{} data={{{}}} />",
            AutoInsertedComponentName::AutoInsertedMarkdownLink,
            serde_json::to_string(self).unwrap_or(javascript_null_prop())
        ))
    }
}

impl MarkdownComponentResult for MarkdownLinkTarget {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        // `slide:` and `id:` links are anchors once compiled, which Markdown understands.
        Ok(format!("[{}]({})", self.children().render(res)?, self.href()))
    }
}

impl PlainTextComponentResult for MarkdownLinkTarget {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.children().render(res)
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    use super::*;

    fn parse(source: &str) -> MarkdownLinkTarget {
        let mut wrapped = wrap_test_conundrum_content(source);
        MarkdownLinkTarget::parse_input_string(&mut wrapped).expect("Parses the link.")
    }

    #[test]
    fn reads_the_text_and_url() {
        let link = parse("[My text here](https://google.com)");
        assert_eq!(link.href(), "https://google.com");
        assert_eq!(
            link.children().render(wrap_test_conundrum_content("").state).expect("Renders"),
            "My text here"
        );
    }

    #[test]
    fn a_note_link_is_recorded_as_outgoing() {
        let mut wrapped = wrap_test_conundrum_content("[This is\nmy link](note:My Note#top)");
        let link = MarkdownLinkTarget::parse_input_string(&mut wrapped).expect("Parses the link.");
        assert!(wrapped.input.is_empty());
        assert_eq!(link.href(), "note:My Note#top");
        let state = wrapped.state.read_arc();
        assert!(state.data.outgoing_links.iter().any(|l| l.link_to_note_id == "My Note"));
    }

    #[test]
    fn a_note_link_may_point_at_an_element() {
        match parse("[x](note:xyz#myDomId)") {
            MarkdownLinkTarget::NoteId(l) => {
                assert_eq!(l.note_id, "xyz");
                assert_eq!(l.dom_id.map(|d| d.value()), Some("myDomId".to_string()));
            }
            other => panic!("Expected a note link, got {:?}", other),
        }
    }

    #[test]
    fn the_text_may_be_an_image() {
        let link = parse("[![alt](a.png)](https://google.com)");
        assert_eq!(link.href(), "https://google.com");
        assert!(matches!(
            link.children().0.first(),
            Some(crate::lang::elements::parsed_elements::ParsedElement::ReactComponentSelfClosing(_))
        ));
    }

    #[test]
    fn leaves_input_alone_when_it_is_not_a_link() {
        let mut wrapped = wrap_test_conundrum_content("[not a link] (x)");
        assert!(MarkdownLinkTarget::parse_input_string(&mut wrapped).is_err());
        assert_eq!(wrapped.input, "[not a link] (x)");
    }
}
