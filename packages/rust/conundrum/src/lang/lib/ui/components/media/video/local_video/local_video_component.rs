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
                ui_params::is_library_asset_reference,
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

/// ## Video
///
/// Embeds a video from the host app's library, like a lab demonstration added on Fluster's Assets
/// page, and plays it in place with HTML `<video>`. The video is found by its `id`, which is set
/// (and can be changed) on the Assets page, the same way `Audio` and `Model` find theirs.
///
/// The host serves the video at `<base>video/<id>` and its poster frame at
/// `<base>video-thumbnail/<id>` (`UIParams::asset_base_url`). Without an asset library, the video
/// shows as a card with its label.
///
/// A video that isn't in a library can be played from a URL with `src` instead. (`path`, which
/// earlier versions of this component took, still works as `src`.)
///
/// The full user-facing documentation lives in `embedded/component_docs/video-full.mdx` and is
/// registered through [`video_component_config`](super::video_config::video_component_config).
///
/// ### Properties
///
/// - `id`: the video's id in the library: letters, digits, `-` and `_`. Required unless `src` is
///   given.
/// - `src` (optional): a URL to play instead, like `https://example.com/demo.mp4`. A bare name
///   (`src="titration"`) is a library id, as with `Image`.
/// - `title` (optional): the caption under the video. Without one there's no caption.
/// - Any sizable property.
///
/// ### Example
///
/// ```tsx
/// <Video id="titration-demo" title="Titration, slowed down" maxWidth="large" />
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Template)]
#[template(path = "components/media/video/video.html")]
pub struct LocalVideoComponent {
    /// The video's id in the host's library, when it's from the library.
    pub id: Option<ConundrumString>,
    /// The caption. None when not set.
    pub title: Option<ConundrumString>,
    /// What the `<video>` plays: the video's URL in the host's asset library, or the `src` URL.
    /// Safe to write into an attribute as it is.
    pub src: Option<String>,
    /// The poster frame's URL in the host's asset library, for library videos.
    pub poster: Option<String>,
    pub sizable: SizablePropsGroup,
}

impl LocalVideoComponent {
    /// The caption, when there's a title.
    pub fn caption(&self) -> Option<String> {
        self.title.as_ref().map(|t| t.0.trim().to_string()).filter(|t| !t.is_empty())
    }

    /// The label used in text formats and on the card: the title, the id, or "Video".
    pub fn label(&self) -> String {
        self.caption()
            .or_else(|| self.id.as_ref().map(|id| id.0.clone()))
            .unwrap_or_else(|| "Video".to_string())
    }

    /// The figure's DOM id, for library videos: `video-<id>`.
    pub fn dom_id(&self) -> Option<String> {
        self.id.as_ref().map(|id| format!("video-{}", id.0))
    }

    /// Tailwind classes for the figure, merged with the user's sizable properties.
    pub fn container_classes(&self) -> String {
        tw_merge::tw_merge!("cdrm-video-figure not-prose flex flex-col gap-2 w-full max-w-[720px] my-4",
                            self.sizable.as_class(SizablePropsOutputTarget::General))
    }

    pub fn icon(&self) -> EmbeddedIcon {
        EmbeddedIcon::Play
    }
}

/// A URL the user wrote, made safe to put inside a double-quoted attribute without further
/// escaping: `&` becomes `&amp;`, and quotes and angle brackets are percent-encoded.
fn attribute_safe_url(url: &str) -> String {
    url.trim()
       .replace('&', "&amp;")
       .replace('"', "%22")
       .replace('\'', "%27")
       .replace('<', "%3C")
       .replace('>', "%3E")
}

/// The error for an id that isn't letters, digits, `-` and `_`.
fn invalid_id(id: &str) -> ErrMode<ConundrumErrorVariant> {
    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
        "Invalid video id",
        &format!("`{}` isn't a valid video id. Ids use letters, digits, `-` and `_`, like `titration-demo`.", id),
    )))
}

impl HtmlJsComponentResult for LocalVideoComponent {
    fn to_html_js_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        self.render().map_err(|e| {
                         eprintln!("Error: {:#?}", e);
                         ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                     })
    }
}

impl PlainTextComponentResult for LocalVideoComponent {
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("Video: {}", self.label()))
    }
}

impl MarkdownComponentResult for LocalVideoComponent {
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("🎬 {}", self.label()))
    }
}

impl ConundrumComponent for LocalVideoComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::LocalVideo)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let id = props.get_string("id", None).ok().filter(|id| !id.0.trim().is_empty());
        let src_prop = props.get_string("src", None)
                            .or_else(|_| props.get_string("path", None))
                            .ok()
                            .map(|s| s.0.trim().to_string())
                            .filter(|s| !s.is_empty());
        if let Some(id) = &id {
            if !id.0.chars().all(is_media_id_char) {
                return Err(invalid_id(&id.0));
            }
        }
        let title = props.get_string("title", None).ok();
        let sizable = SizablePropsGroup::from_jsx_props(&props, "").unwrap_or_default();

        let library_video = src_prop.as_ref().is_none_or(|src| is_library_asset_reference(src));
        let read_state = state.read_arc();
        let (id, src, poster) = match (id, src_prop) {
            // A URL, or a library id written as `src`.
            (id, Some(src)) => {
                if is_library_asset_reference(&src) {
                    if !src.chars().all(is_media_id_char) {
                        return Err(invalid_id(&src));
                    }
                    let library_id = ConundrumString(src.clone());
                    (Some(library_id),
                     read_state.ui_params.asset_url("video", &src),
                     read_state.ui_params.asset_url("video-thumbnail", &src))
                } else {
                    (id, Some(attribute_safe_url(&src)), None)
                }
            }
            (Some(id), None) => {
                let src = read_state.ui_params.asset_url("video", &id.0);
                let poster = read_state.ui_params.asset_url("video-thumbnail", &id.0);
                (Some(id), src, poster)
            }
            (None, None) => {
                return Err(ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                    "A video needs an id",
                    "An `id` is required for the Video component: the video's id, from the Assets page. Use `src` for a video's URL instead.",
                ))));
            }
        };
        drop(read_state);
        // Only a library video is an asset; `src` as a URL leaves `poster` unset and isn't one.
        if let Some(library_id) = id.as_ref().filter(|_| library_video) {
            state.write_arc().data.add_asset(crate::output::parsing_result::asset_reference_result::AssetType::Video, &library_id.0);
        }
        Ok(LocalVideoComponent { id,
                                 title,
                                 src,
                                 poster,
                                 sizable })
    }
}

impl ConundrumComponentResult for LocalVideoComponent {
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

    fn state_with_library() -> ArcState {
        let state = wrap_test_conundrum_content("").state;
        state.write_arc().ui_params.asset_base_url = Some("fluster-asset://".to_string());
        state
    }

    #[test]
    fn plays_a_library_video() {
        let video = LocalVideoComponent::from_props(props(r#"id="titration-demo" title="Titration""#), None, state_with_library())
            .expect("Reads the Video component's properties.");
        let html = video.render().expect("Renders the Video component.");
        assert!(html.contains(r#"src="fluster-asset://video/titration-demo""#), "{}", html);
        assert!(html.contains(r#"poster="fluster-asset://video-thumbnail/titration-demo""#), "{}", html);
        assert!(html.contains("<video"), "{}", html);
        assert!(html.contains("controls"), "{}", html);
        assert!(html.contains("<figcaption"), "{}", html);
        assert!(html.contains(r#"id="video-titration-demo""#), "{}", html);
    }

    #[test]
    fn a_card_without_an_asset_library() {
        let state = wrap_test_conundrum_content("").state;
        let video = LocalVideoComponent::from_props(props(r#"id="titration-demo""#), None, state)
            .expect("Reads the Video component's properties.");
        let html = video.render().expect("Renders the Video component.");
        assert!(!html.contains("<video"), "{}", html);
        assert!(html.contains("titration-demo"), "{}", html);
    }

    #[test]
    fn plays_a_url() {
        let video = LocalVideoComponent::from_props(props(r#"src="https://example.com/a.mp4?x=1&y=2""#), None, state_with_library())
            .expect("Reads a URL.");
        let html = video.render().expect("Renders the Video component.");
        assert!(html.contains(r#"src="https://example.com/a.mp4?x=1&amp;y=2""#), "{}", html);
        assert!(!html.contains("poster="), "{}", html);

        let legacy = LocalVideoComponent::from_props(props(r#"path="https://example.com/b.mp4""#), None, state_with_library())
            .expect("Reads the old `path` property.");
        assert_eq!(legacy.src.as_deref(), Some("https://example.com/b.mp4"));
    }

    #[test]
    fn a_bare_src_is_a_library_id() {
        let video = LocalVideoComponent::from_props(props(r#"src="titration-demo""#), None, state_with_library())
            .expect("Reads a library id given as `src`.");
        assert_eq!(video.src.as_deref(), Some("fluster-asset://video/titration-demo"));
        assert_eq!(video.id.as_ref().map(|id| id.0.as_str()), Some("titration-demo"));
    }

    #[test]
    fn needs_an_id_or_a_src() {
        let state = wrap_test_conundrum_content("").state;
        assert!(LocalVideoComponent::from_props(props(r#"title="Nothing""#), None, Arc::clone(&state)).is_err());
        assert!(LocalVideoComponent::from_props(props(r#"id="not valid""#), None, state).is_err());
    }

    #[test]
    fn text_formats_use_the_label() {
        let state = wrap_test_conundrum_content("").state;
        let video = LocalVideoComponent::from_props(props(r#"id="demo" title="Demo""#), None, Arc::clone(&state))
            .expect("Reads the Video component's properties.");
        assert_eq!(video.to_markdown(Arc::clone(&state)).unwrap(), "🎬 Demo");
        assert_eq!(video.to_plain_text(state).unwrap(), "Video: Demo");
    }
}
