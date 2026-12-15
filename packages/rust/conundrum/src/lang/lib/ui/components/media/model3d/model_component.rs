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
                parse_state::ConundrumModifier,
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

/// ## Model
///
/// Embeds a 3D model (USDZ) from the host app's library, like an object captured with Fluster on
/// the iPad. The model is found by its `id`, which is set (and can be changed) on Fluster's Assets
/// page.
///
/// In the page, above a card linking to the model's file in the host's library
/// (`<base>model/<id>`), which the host opens in its 3D viewer (Fluster) or Safari in AR Quick Look:
///
/// - With [`ConundrumModifier::UseAppleModelElement`], Apple's HTML `<model>` element, which
///   Safari 27 (iOS, iPadOS and macOS 27) and visionOS show in 3D, to turn and zoom in the page.
/// - Without it, the model's picture (the host's thumbnail, `<base>model-thumbnail/<id>`), which
///   opens the viewer. A model without a thumbnail shows the card only.
///
/// Both need the host's asset library (`UIParams::asset_base_url`); without one, only the card
/// shows.
///
/// The full user-facing documentation lives in `embedded/component_docs/model-full.mdx` and is
/// registered through [`model_component_config`](super::model_config::model_component_config).
///
/// ### Properties
///
/// - `id` (required): the model's id: letters, digits, `-` and `_`.
/// - `title` (optional): the label on the card. Defaults to the id.
/// - `rotation` (optional), how the model turns in Apple's `<model>` element:
///   - `free` (default): drag in any direction to turn it all the way around, like Fluster's
///     viewer. The element's stage mode is off and its `entityTransform` follows the drag.
///   - `turntable`: Safari's own orbit mode (`stagemode="orbit"`): it spins around, and tilting
///     springs back level.
///   - `none`: the model stays still.
/// - Any sizable property.
///
/// ### Example
///
/// ```tsx
/// <Model id="lunar-lander" title="Apollo lunar module" rotation="turntable" maxWidth="large" />
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Template)]
#[template(path = "components/media/model3d/model.html")]
pub struct ModelComponent {
    /// The model's id in the host's library.
    pub id: ConundrumString,
    /// The label on the card. The id when not set.
    pub title: Option<ConundrumString>,
    /// The model file's URL in the host's asset library, when the host has one.
    pub src: Option<String>,
    /// The model's picture in the host's asset library, when the host has one.
    pub poster: Option<String>,
    /// Whether to render Apple's `<model>` element ([`ConundrumModifier::UseAppleModelElement`]).
    pub apple_model_element: bool,
    /// How the model turns in the `<model>` element.
    pub rotation: ModelRotation,
    pub sizable: SizablePropsGroup,
}

/// How a model turns in Apple's `<model>` element: the `Model` component's `rotation` property.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ModelRotation {
    /// Any direction, all the way around (stage mode off, `entityTransform` follows the drag).
    #[default]
    Free,
    /// Safari's orbit stage mode: spins around; tilting springs back level.
    Turntable,
    /// The model stays still.
    None,
}

impl ModelRotation {
    /// The value as written in the `rotation` property.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "free" => Some(Self::Free),
            "turntable" => Some(Self::Turntable),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// The `<model>` element's handlers for free rotation. They keep the drag in
/// `this.cdrmRotation`: the element's own transform when the first drag began (`base`), the turn
/// so far (`yaw`, `pitch`, in degrees), and where the current drag started. Inline handlers,
/// because hosts insert note HTML without running `<script>` elements.
const FREE_ROTATION_HANDLERS: &str = concat!(
    r#" onpointerdown="const r=this.cdrmRotation??={yaw:0,pitch:0};r.base??=this.entityTransform;"#,
    r#"r.start=[event.clientX,event.clientY,r.yaw,r.pitch];this.setPointerCapture(event.pointerId);""#,
    r#" onpointermove="const r=this.cdrmRotation;if(!r||!r.start||!r.base)return;"#,
    r#"r.yaw=r.start[2]+(event.clientX-r.start[0])*0.5;r.pitch=r.start[3]+(event.clientY-r.start[1])*0.5;"#,
    r#"this.entityTransform=r.base.multiply(new DOMMatrix().rotate(r.pitch,r.yaw,0));""#,
    r#" onpointerup="if(this.cdrmRotation)this.cdrmRotation.start=null;""#,
    r#" onpointercancel="if(this.cdrmRotation)this.cdrmRotation.start=null;""#
);

impl ModelComponent {
    /// The label shown on the card.
    pub fn label(&self) -> String {
        self.title.as_ref().map(|t| t.0.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| self.id.0.clone())
    }

    /// Tailwind classes for the figure, merged with the user's sizable properties.
    pub fn container_classes(&self) -> String {
        tw_merge::tw_merge!("cdrm-model-figure not-prose flex flex-col gap-2 w-full max-w-[640px] my-4",
                            self.sizable.as_class(SizablePropsOutputTarget::General))
    }

    pub fn icon(&self) -> EmbeddedIcon {
        EmbeddedIcon::Box
    }

    /// The `<model>` element's attributes for `rotation`: its stage mode, or the free-rotation
    /// handlers. With `touch-action: pan-y`, a vertical swipe on a touch screen still scrolls the
    /// note (the browser cancels the drag), and a sideways one turns the model; a mouse or
    /// trackpad turns it any way.
    pub fn model_attributes(&self) -> String {
        let style = "aspect-ratio: 4 / 3;";
        match self.rotation {
            ModelRotation::Free => {
                format!(r#" style="{} touch-action: pan-y; cursor: grab;"{}"#, style, FREE_ROTATION_HANDLERS)
            }
            ModelRotation::Turntable => format!(r#" stagemode="orbit" style="{}""#, style),
            ModelRotation::None => format!(r#" style="{}""#, style),
        }
    }

    /// The `<source>` type. The host serves USDZ, which is what Object Capture and photo
    /// reconstruction make.
    pub fn mime_type(&self) -> &'static str {
        "model/vnd.usdz+zip"
    }
}

impl HtmlJsComponentResult for ModelComponent {
    fn to_html_js_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        self.render().map_err(|e| {
                         eprintln!("Error: {:#?}", e);
                         ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                     })
    }
}

impl PlainTextComponentResult for ModelComponent {
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("3D model: {}", self.label()))
    }
}

impl MarkdownComponentResult for ModelComponent {
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("🧊 {}", self.label()))
    }
}

impl ConundrumComponent for ModelComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Model)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let id = props.get_string("id", Some("An `id` is required for the Model component: the model's id, from the Assets page."))
                      .map_err(ErrMode::Cut)?;
        if id.0.is_empty() || !id.0.chars().all(is_media_id_char) {
            return Err(ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                "Invalid model id",
                &format!("`{}` isn't a valid model id. Ids use letters, digits, `-` and `_`, like `lunar-lander`.", id.0),
            ))));
        }
        let title = props.get_string("title", None).ok();
        let rotation = match props.get_string("rotation", None).ok() {
            Some(value) => ModelRotation::parse(&value.0).ok_or_else(|| {
                ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                    "Invalid model rotation",
                    &format!("`{}` isn't a rotation. Use `free`, `turntable` or `none`.", value.0),
                )))
            })?,
            None => ModelRotation::default(),
        };
        let sizable = SizablePropsGroup::from_jsx_props(&props, "").unwrap_or_default();
        let read_state = state.read_arc();
        let src = read_state.ui_params.asset_url("model", &id.0);
        let poster = read_state.ui_params.asset_url("model-thumbnail", &id.0);
        let apple_model_element = read_state.contains_modifier(&ConundrumModifier::UseAppleModelElement);
        drop(read_state);
        state.write_arc().data.add_asset(crate::output::parsing_result::asset_reference_result::AssetType::Model, &id.0);
        Ok(ModelComponent { id,
                            title,
                            src,
                            poster,
                            apple_model_element,
                            rotation,
                            sizable })
    }
}

impl ConundrumComponentResult for ModelComponent {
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
    fn a_card_without_an_asset_library() {
        let state = wrap_test_conundrum_content("").state;
        let model = ModelComponent::from_props(props(r#"id="lunar-lander" title="Lander""#), None, state)
            .expect("Reads the Model component's properties.");
        let html = model.render().expect("Renders the Model component.");
        assert!(!html.contains("href="), "{}", html);
        assert!(html.contains("Lander"), "{}", html);
        assert!(!html.contains("<model"), "{}", html);
    }

    #[test]
    fn a_model_element_with_the_modifier() {
        let state = wrap_test_conundrum_content("").state;
        {
            let mut write = state.write_arc();
            write.ui_params.asset_base_url = Some("fluster-asset://".to_string());
            write.modifiers.push(ConundrumModifier::UseAppleModelElement);
        }
        let model = ModelComponent::from_props(props(r#"id="lunar-lander""#), None, state)
            .expect("Reads the Model component's properties.");
        let html = model.render().expect("Renders the Model component.");
        assert!(html.contains(r#"<source src="fluster-asset://model/lunar-lander""#), "{}", html);
        assert!(!html.contains("model-thumbnail"), "{}", html);
    }

    #[test]
    fn a_picture_without_the_modifier() {
        let state = wrap_test_conundrum_content("").state;
        state.write_arc().ui_params.asset_base_url = Some("fluster-asset://".to_string());
        let model = ModelComponent::from_props(props(r#"id="lunar-lander""#), None, state)
            .expect("Reads the Model component's properties.");
        let html = model.render().expect("Renders the Model component.");
        assert!(!html.contains("<model"), "{}", html);
        assert!(html.contains(r#"<img src="fluster-asset://model-thumbnail/lunar-lander""#), "{}", html);
        assert!(html.contains(r#"href="fluster-asset://model/lunar-lander""#), "{}", html);
        assert!(!html.contains("model:lunar-lander"), "{}", html);
    }

    #[test]
    fn rotates_freely_by_default() {
        let state = wrap_test_conundrum_content("").state;
        {
            let mut write = state.write_arc();
            write.ui_params.asset_base_url = Some("fluster-asset://".to_string());
            write.modifiers.push(ConundrumModifier::UseAppleModelElement);
        }
        let model = ModelComponent::from_props(props(r#"id="lunar-lander""#), None, Arc::clone(&state))
            .expect("Reads the Model component's properties.");
        assert_eq!(model.rotation, ModelRotation::Free);
        let html = model.render().expect("Renders the Model component.");
        assert!(!html.contains("stagemode"), "{}", html);
        assert!(html.contains("onpointermove="), "{}", html);
        assert!(html.contains("entityTransform"), "{}", html);

        let turntable = ModelComponent::from_props(props(r#"id="lunar-lander" rotation="turntable""#), None, Arc::clone(&state))
            .expect("Reads a turntable rotation.");
        let html = turntable.render().expect("Renders the Model component.");
        assert!(html.contains(r#"stagemode="orbit""#), "{}", html);
        assert!(!html.contains("onpointermove="), "{}", html);

        let still = ModelComponent::from_props(props(r#"id="lunar-lander" rotation="none""#), None, Arc::clone(&state))
            .expect("Reads a fixed rotation.");
        let html = still.render().expect("Renders the Model component.");
        assert!(!html.contains("stagemode") && !html.contains("onpointermove="), "{}", html);

        assert!(ModelComponent::from_props(props(r#"id="lunar-lander" rotation="sideways""#), None, state).is_err());
    }

    #[test]
    fn rejects_an_invalid_id() {
        let state = wrap_test_conundrum_content("").state;
        assert!(ModelComponent::from_props(props(r#"id="not valid""#), None, state).is_err());
    }
}
