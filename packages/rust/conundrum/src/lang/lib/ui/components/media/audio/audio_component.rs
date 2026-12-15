use std::sync::Arc;

use askama::Template;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::component_trait::ConundrumComponent,
            shared_props::sizable::{SizablePropsGroup, SizablePropsOutputTarget},
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::{
        general::component_constants::{any_component_id::AnyComponentName, component_names::EmbeddableComponentName},
        html::icons::embedded_web_icons::EmbeddedIcon,
    },
    parsers::{
        conundrum::logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
        markdown::links::audio_timestamp::is_media_id_char,
    },
};

/// ## Audio
///
/// Embeds an audio recording from the host app's library, like a lecture recorded in Fluster. The
/// recording is found by its `id`, which is set (and can be changed) on Fluster's Assets page.
/// In the page it's a card with a play button: the host app plays it, with its transcript.
///
/// The full user-facing documentation lives in `embedded/component_docs/audio-full.mdx` and is
/// registered through [`audio_component_config`](super::audio_config::audio_component_config).
///
/// ### Properties
///
/// - `id` (required): the recording's id: letters, digits, `-` and `_`.
/// - `title` (optional): the label on the card. Defaults to the id.
/// - Any sizable property.
///
/// ### Example
///
/// ```tsx
/// <Audio id="lecture4" title="Lecture 4: Entropy" />
/// ```
///
/// Link to a moment in it with `[the proof](audio:lecture4@12:30)`, which plays it from 12
/// minutes 30 seconds. See [`AudioTimestampLink`](crate::parsers::markdown::links::audio_timestamp::AudioTimestampLink).
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Template)]
#[template(path = "components/media/audio/audio.html")]
pub struct AudioComponent {
    /// The recording's id in the host's library.
    pub id: ConundrumString,
    /// The label on the card. The id when not set.
    pub title: Option<ConundrumString>,
    pub sizable: SizablePropsGroup,
}

impl AudioComponent {
    /// The label shown on the card.
    pub fn label(&self) -> String {
        self.title.as_ref().map(|t| t.0.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| self.id.0.clone())
    }

    /// Tailwind classes for the card, merged with the user's sizable properties.
    pub fn container_classes(&self) -> String {
        tw_merge::tw_merge!("cdrm-audio not-prose flex items-center gap-3 w-fit max-w-full my-4 px-3 py-2 rounded-lg border bg-fd-card text-fd-card-foreground no-underline cursor-pointer",
                            self.sizable.as_class(SizablePropsOutputTarget::General))
    }

    pub fn play_icon(&self) -> EmbeddedIcon {
        EmbeddedIcon::Play
    }
}

impl HtmlJsComponentResult for AudioComponent {
    fn to_html_js_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        self.render().map_err(|e| {
                         eprintln!("Error: {:#?}", e);
                         ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                     })
    }
}

impl PlainTextComponentResult for AudioComponent {
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("Audio recording: {}", self.label()))
    }
}

impl MarkdownComponentResult for AudioComponent {
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("[🎙 {}](audio:{})", self.label(), self.id))
    }
}

impl ConundrumComponent for AudioComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Audio)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let id = props.get_string("id",
                                  Some("An `id` is required for the Audio component: the recording's id, from the Assets page."))
                      .map_err(ErrMode::Cut)?;
        if id.0.is_empty() || !id.0.chars().all(is_media_id_char) {
            return Err(ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                "Invalid audio id",
                &format!("`{}` isn't a valid audio id. Ids use letters, digits, `-` and `_`, like `lecture-4`.", id.0),
            ))));
        }
        let title = props.get_string("title", None).ok();
        let sizable = SizablePropsGroup::from_jsx_props(&props, "").unwrap_or_default();
        state.write_arc().data.add_asset(crate::output::parsing_result::asset_reference_result::AssetType::Audio, &id.0);
        Ok(AudioComponent { id, title, sizable })
    }
}

impl ConundrumComponentResult for AudioComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        if state.targets_html_js() {
            drop(state);
            self.to_html_js_component(Arc::clone(&res))
        } else if state.is_plain_text() {
            drop(state);
            self.to_plain_text(res)
        } else {
            drop(state);
            self.to_markdown(res)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    use super::*;

    fn props(source: &str) -> ConundrumObject {
        let mut input = wrap_test_conundrum_content(source);
        ConundrumObject::from_single_line_property_string_parser(&mut input).expect("Parses the properties.")
    }

    #[test]
    fn reads_its_properties() {
        let state = wrap_test_conundrum_content("").state;
        let audio = AudioComponent::from_props(props(r#"id="lecture-4" title="Lecture 4""#), None, state)
            .expect("Reads the Audio component's properties.");
        assert_eq!(audio.id.0, "lecture-4");
        assert_eq!(audio.label(), "Lecture 4");
        let html = audio.render().expect("Renders the Audio component.");
        assert!(html.contains(r#"href="audio:lecture-4""#), "{}", html);
        assert!(html.contains("Lecture 4"), "{}", html);
    }

    #[test]
    fn rejects_an_invalid_id() {
        let state = wrap_test_conundrum_content("").state;
        assert!(AudioComponent::from_props(props(r#"id="not valid""#), None, state).is_err());
    }
}
