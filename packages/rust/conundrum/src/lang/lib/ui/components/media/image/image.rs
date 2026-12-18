use std::sync::Arc;

use askama::Template;
use serde::Serialize;
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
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
}

impl HTMLTemplatePossiblyRepresentable<AnyImageHtmlTemplate> for Image {
    fn to_template(&self, state: ArcState) -> ConundrumModalResult<AnyImageHtmlTemplate> {
        let rendered_caption = match &self.caption {
            Some(caption) => Some(caption.render(Arc::clone(&state))?),
            None => None,
        };
        let caption = figure_caption_html(self.figure_index, rendered_caption.as_deref());
        if caption.is_some() || self.title.is_some() {
            Ok(AnyImageHtmlTemplate::WithCaption(ImageHtmlTemplateWithCaption { caption,
                                                                                 title: self.title.clone(),
                                                                                 figure_id: self.figure_id
                                                                                                .as_ref()
                                                                                                .map(|id| figure_dom_id(&id.0)),
                                                                                 cover: self.cover.is_some_and(|b| b.0),
                                                                                 caption_left: self.caption_left
                                                                                                   .map(|x| x.0)
                                                                                                   .unwrap_or_default(),
                                                                                 caption_right: self.caption_right
                                                                                                    .map(|x| x.0)
                                                                                                    .unwrap_or_default(),
                                                                                 sizable: self.sizable
                                                                                              .as_ref()
                                                                                              .cloned()
                                                                                              .unwrap_or_default(),
                                                                                 img_templ: ImageHtmlTemplate { id: self.id.clone(),
                                                                                                                sizable: self.sizable
                                                                                                                             .as_ref()
                                                                                                                             .cloned()
                                                                                                                             .unwrap_or_default(),
                                                                                                                src: self.html_src(&state),
                                                                                                                cover: self.cover
                                                                                                                           .map(|x| x.0)
                                                                                                                           .unwrap_or_default(),
                                                                                                                contain: self.contain
                                                                                                                             .map(|x| x.0)
                                                                                                                             .unwrap_or_default(),
                                                                                                                alt: self.alt.clone() } }))
        } else {
            Ok(AnyImageHtmlTemplate::NoCaption(ImageHtmlTemplate { id: self.id.clone(),
                                                                   sizable: self.sizable
                                                                                .as_ref()
                                                                                .cloned()
                                                                                .unwrap_or_default(),
                                                                   src: self.html_src(&state),
                                                                   cover: self.cover
                                                                              .map(|x| x.0)
                                                                              .unwrap_or_default(),
                                                                   contain: self.contain
                                                                                .map(|x| x.0)
                                                                                .unwrap_or_default(),
                                                                   alt: self.alt.clone() }))
        }
    }
}

impl Image {
    /// The `caption` property: Conundrum content, written as content or as a string.
    pub fn caption_from_props(props: &ConundrumObject, state: &ArcState) -> Option<Children> {
        Children::from_jsx_props(props, "caption").ok().or_else(|| {
            ConundrumString::from_jsx_props(props, "caption").ok()
                                                             .and_then(|s| s.to_children(Arc::clone(state)).ok())
        })
    }

    /// The `src` for the page: a library name or path (`src="diagram"`) becomes the host's asset
    /// URL when it has an asset library (Fluster's images), and anything else is used as written.
    pub fn html_src(&self, state: &ArcState) -> ConundrumString {
        if is_library_asset_reference(&self.src.0) {
            if let Some(url) = state.read_arc().ui_params.asset_url("image", &self.src.0) {
                return ConundrumString(url);
            }
        }
        self.src.clone()
    }
}

impl InlineMarkdownComponentResult for Image {
    fn to_inline_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_markdown(res)
    }
}

impl MarkdownComponentResult for Image {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut s = format!("![{}]({})", self.alt.as_ref().map(|a| a.to_string()).unwrap_or_default(), self.src);
        let caption = match &self.caption {
            Some(c) => Some(c.render(res)?),
            None => None,
        };
        if let Some(caption) = figure_caption_text(self.figure_index, caption.as_deref(), true) {
            s += &format!("\n\n_{}_", caption);
        }
        Ok(s)
    }
}

impl PlainTextComponentResult for Image {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        let caption = match &self.caption {
            Some(c) => Some(c.render(res)?),
            None => None,
        };
        let caption = figure_caption_text(self.figure_index, caption.as_deref(), false).unwrap_or_default();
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
        let src = ConundrumString::from_jsx_props(&props, "src").map_err(|e| {
                    eprintln!("Error: {:#?}", e);
                    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details("Missing Source", "Every image requires a valid `src` property. This property should be a string and point to an image url.")))
                })?;
        let alt = ConundrumString::from_jsx_props(&props, "alt").ok();
        let sizable = SizablePropsGroup::from_jsx_props(&props, "").ok();
        let caption = Self::caption_from_props(&props, &state);
        let caption_left = ConundrumBoolean::from_jsx_props(&props, "captionLeft").ok();
        let caption_right = ConundrumBoolean::from_jsx_props(&props, "captionRight").ok();
        let contain = ConundrumBoolean::from_jsx_props(&props, "contain").ok();
        let cover = ConundrumBoolean::from_jsx_props(&props, "cover").ok();
        let mut write_state = state.write_arc();
        let id = write_state.dom.new_id();
        if is_library_asset_reference(&src.0) {
            write_state.data.add_asset(crate::output::parsing_result::asset_reference_result::AssetType::Image, &src.0);
        }
        drop(write_state);
        let figure_id = ConundrumString::from_jsx_props(&props, "id").ok();
        let figure_index = register_figure(&state, figure_id.as_ref().map(|id| id.0.as_str()));
        Ok(Image { figure_id,
                   figure_index, sizable,
                   caption,
                   caption_left,
                   caption_right,
                   contain,
                   cover,
                   src,
                   title: None,
                   alt,
                   id })
    }
}
