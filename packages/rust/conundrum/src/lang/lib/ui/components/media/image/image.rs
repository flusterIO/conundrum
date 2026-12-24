use std::sync::Arc;

use askama::Template;
use serde::Serialize;
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::shared::traits::from_with_state::FromWithState,
        lib::ui::{
            components::{
                academic::figure_reference::figure_caption::{
                    figure_caption_html, figure_caption_text, figure_dom_id, register_figure,
                },
                component_trait::ConundrumComponent,
                media::image::{
                    any_image_html_templ::AnyImageHtmlTemplate, image_html_templ::ImageHtmlTemplate,
                    image_html_templ_with_caption::ImageHtmlTemplateWithCaption,
                },
            },
            shared_props::sizable::SizablePropsGroup,
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
            ui_types::children::Children,
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                ui_params::is_library_asset_reference,
            },
            traits::{
                conundrum_input::ArcState, conundrum_template::HTMLTemplatePossiblyRepresentable,
                fluster_component_result::ConundrumComponentResult, html_js_component_result::HtmlJsComponentResult,
                inline_markdown_component_result::InlineMarkdownComponentResult,
                markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::{
        general::component_constants::{any_component_id::AnyComponentName, component_names::EmbeddableComponentName},
        html::dom::dom_id::DOMId,
        parsing_result::asset_reference_result::AssetType,
    },
    parsers::conundrum::logic::{
        bool::boolean::ConundrumBoolean, object::object::ConundrumObject, string::conundrum_string::ConundrumString,
    },
};

#[typeshare]
#[derive(Debug, Serialize, serde::Deserialize, Clone)]
pub struct Image {
    pub sizable: Option<SizablePropsGroup>,
    pub src: ConundrumString,
    /// Shown above the image. Set by components that show their own image, like `Paper`.
    pub title: Option<ConundrumString>,
    pub caption: Option<Children>,
    pub caption_left: Option<ConundrumBoolean>,
    pub caption_right: Option<ConundrumBoolean>,
    pub contain: Option<ConundrumBoolean>,
    pub cover: Option<ConundrumBoolean>,
    pub alt: Option<ConundrumString>,
    /// An id is required to make sure all figures are counted.
    pub id: DOMId,
    /// The user's `id`, which makes this a numbered figure that `FigRef` can reference.
    pub figure_id: Option<ConundrumString>,
    /// The figure's zero based index, when it has a `figure_id`.
    pub figure_index: Option<u32>,
    /// True when `sizable` has a default height from a component that shows its own image, like
    /// `Paper`, rather than one the user gave. It's for notes: a slide has its own default.
    #[serde(default)]
    pub uses_default_height: bool,
}

impl HTMLTemplatePossiblyRepresentable<AnyImageHtmlTemplate> for Image {
    fn to_template(&self, state: ArcState) -> ConundrumModalResult<AnyImageHtmlTemplate> {
        let is_set = |property: &Option<ConundrumBoolean>| property.as_ref().is_some_and(|b| b.0);
        let rendered_caption = match &self.caption {
            Some(caption) => Some(caption.render(Arc::clone(&state))?),
            None => None,
        };
        let caption = figure_caption_html(self.figure_index, rendered_caption.as_deref());
        let sizable = self.sizable.clone().unwrap_or_default();
        let img_templ = ImageHtmlTemplate { id: self.id.clone(),
                                            sizable: sizable.clone(),
                                            src: self.html_src(&state),
                                            alt: self.alt.clone(),
                                            contain: is_set(&self.contain),
                                            cover: is_set(&self.cover),
                                            uses_default_height: self.uses_default_height };
        if caption.is_none() && self.title.is_none() {
            return Ok(AnyImageHtmlTemplate::NoCaption(img_templ));
        }
        Ok(AnyImageHtmlTemplate::WithCaption(ImageHtmlTemplateWithCaption { caption,
                                                                             title: self.title.clone(),
                                                                             figure_id: self.figure_id
                                                                                            .as_ref()
                                                                                            .map(|id| figure_dom_id(&id.0)),
                                                                             cover: is_set(&self.cover),
                                                                             caption_left: is_set(&self.caption_left),
                                                                             caption_right: is_set(&self.caption_right),
                                                                             sizable,
                                                                             img_templ }))
    }
}

impl From<ConundrumObject> for Image {
    /// Every property of an image that can be read from the properties alone. Use
    /// [`Image::from_with_state`] for an image in a note, which adds what depends on the note.
    fn from(props: ConundrumObject) -> Self {
        Image { sizable: SizablePropsGroup::from_jsx_props(&props, "").ok(),
                src: ConundrumString::from_jsx_props(&props, "src").unwrap_or_default(),
                title: None,
                caption: Children::from_jsx_props(&props, "caption").ok(),
                caption_left: ConundrumBoolean::from_jsx_props(&props, "captionLeft").ok(),
                caption_right: ConundrumBoolean::from_jsx_props(&props, "captionRight").ok(),
                contain: ConundrumBoolean::from_jsx_props(&props, "contain").ok(),
                cover: ConundrumBoolean::from_jsx_props(&props, "cover").ok(),
                alt: ConundrumString::from_jsx_props(&props, "alt").ok(),
                id: DOMId::new(String::new()),
                figure_id: ConundrumString::from_jsx_props(&props, "id").ok(),
                figure_index: None,
                uses_default_height: false }
    }
}

impl FromWithState<ConundrumObject> for Image {
    /// The image as part of a note: with a caption written as a string compiled, its DOM id, and
    /// its figure number. Components that show their own image, like `Paper`, start from this too.
    fn from_with_state(props: ConundrumObject, state: ArcState) -> ConundrumModalResult<Self> {
        let written_caption = ConundrumString::from_jsx_props(&props, "caption").ok();
        let mut image = Image::from(props);
        if image.caption.is_none() {
            image.caption = written_caption.and_then(|caption| caption.to_children(Arc::clone(&state)).ok());
        }
        image.id = state.write_arc().dom.new_id();
        image.figure_index = register_figure(&state, image.figure_id.as_ref().map(|id| id.0.as_str()));
        Ok(image)
    }
}

impl Image {
    /// The caption as text, with its `Figure n` label when the image is a numbered figure.
    pub fn caption_text(&self, res: ArcState, bold_label: bool) -> ConundrumModalResult<Option<String>> {
        let caption = match &self.caption {
            Some(caption) => Some(caption.render(res)?),
            None => None,
        };
        Ok(figure_caption_text(self.figure_index, caption.as_deref(), bold_label))
    }

    /// The `src` for the page: a library name or path (`src="diagram"`) becomes the host's asset
    /// URL when it has an asset library (Fluster's images), and anything else is used as written.
    pub fn html_src(&self, state: &ArcState) -> ConundrumString {
        image_html_src(&self.src, state)
    }
}

/// See [`Image::html_src`].
pub fn image_html_src(src: &ConundrumString, state: &ArcState) -> ConundrumString {
    if is_library_asset_reference(&src.0) {
        if let Some(url) = state.read_arc().ui_params.asset_url("image", &src.0) {
            return ConundrumString(url);
        }
    }
    src.clone()
}

/// `![alt](src)`
pub fn image_markdown(src: &ConundrumString, alt: Option<&ConundrumString>) -> String {
    // Markdown needs angle brackets around a `src` with spaces in it.
    let src = if src.0.contains(' ') { format!("<{}>", src) } else { src.to_string() };
    format!("![{}]({})", alt.map(|a| a.to_string()).unwrap_or_default(), src)
}

impl InlineMarkdownComponentResult for Image {
    fn to_inline_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_markdown(res)
    }
}

impl MarkdownComponentResult for Image {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut s = image_markdown(&self.src, self.alt.as_ref());
        if let Some(caption) = self.caption_text(res, true)? {
            s += &format!("\n\n_{}_", caption);
        }
        Ok(s)
    }
}

impl PlainTextComponentResult for Image {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        let caption = self.caption_text(res, false)?.unwrap_or_default();
        let alt = self.alt.as_ref().map(|a| a.to_string()).unwrap_or_default();
        Ok([alt, caption].into_iter().filter(|s| !s.trim().is_empty()).collect::<Vec<String>>().join(" — "))
    }
}

impl HtmlJsComponentResult for Image {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let templ = self.to_template(Arc::clone(&res))?;
        templ.render().map_err(|e| {
            eprintln!("Error: {:#?}", e);
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
        })
    }
}

impl ConundrumComponentResult for Image {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        if state.targets_markdown() {
            drop(state);
            self.to_markdown(res)
        } else if state.targets_html_js() {
            drop(state);
            self.to_html_js_component(res)
        } else {
            drop(state);
            Ok(String::from(""))
        }
    }
}

impl ConundrumComponent for Image {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Image)
    }

    fn from_props(props: ConundrumObject,
                  _: Option<Vec<ParsedElement>>,
                  state: ArcState)
                  -> ConundrumModalResult<Self>
        where Self: Sized {
        ConundrumString::from_jsx_props(&props, "src").map_err(|e| {
                    eprintln!("Error: {:#?}", e);
                    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details("Missing Source", "Every image requires a valid `src` property. It's a URL or an image in your library, or a list of them for a carousel.")))
                })?;
        let image = Image::from_with_state(props, Arc::clone(&state))?;
        if is_library_asset_reference(&image.src.0) {
            state.write_arc().data.add_asset(AssetType::Image, &image.src.0);
        }
        Ok(image)
    }
}
