//! `<Image src={["a", "b"]} />`: several pictures in one figure, shown one at a time. It has its own
//! type and web component (`<cdrm-image-carousel>`), so a single [`Image`] stays simple.

use std::sync::Arc;

use askama::Template;
use serde::{Deserialize, Serialize};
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
                    image::{Image, image_html_src, image_markdown},
                    image_carousel_html_templ::{ImageCarouselHtmlTemplate, ImageCarouselSlideHtml},
                },
            },
            shared_props::sizable::SizablePropsGroup,
            ui_traits::jsx_prop_representable::{FromJsxPropsOptional, FromJsxPropsOptionalWithState},
            ui_types::children::Children,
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
    output::parsing_result::asset_reference_result::AssetType,
    parsers::{
        conundrum::logic::{
            bool::boolean::ConundrumBoolean, object::object::ConundrumObject,
            string::conundrum_string::ConundrumString, token::ConundrumLogicToken,
        },
        react::conundrum_component::ConundrumComponentType,
    },
};

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ImageCarouselSlide {
    pub src: ConundrumString,
    pub alt: Option<ConundrumString>,
}

/// Always has at least two slides: a list of one is an [`Image`].
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ImageCarousel {
    pub sizable: Option<SizablePropsGroup>,
    pub slides: Vec<ImageCarouselSlide>,
    /// Empty without a caption, one item for a caption that every picture shares, and otherwise one
    /// for each slide.
    pub captions: Vec<Children>,
    pub caption_left: Option<ConundrumBoolean>,
    pub caption_right: Option<ConundrumBoolean>,
    pub cover: Option<ConundrumBoolean>,
    /// The user's `id`, which makes the whole carousel one numbered figure.
    pub figure_id: Option<ConundrumString>,
    /// The figure's zero based index, when it has a `figure_id`.
    pub figure_index: Option<u32>,
}

fn invalid(message: &str, details: &str) -> ErrMode<ConundrumErrorVariant> {
    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(message, details)))
}

/// The list of strings at `key`, which has to have one for each picture. `None` when the property
/// isn't a list.
fn list_for_each_picture(props: &ConundrumObject, key: &str, pictures: usize) -> ConundrumModalResult<Option<Vec<String>>> {
    let Some(list) = props.get_array(key) else {
        return Ok(None);
    };
    let message = format!("Invalid Image {key}");
    let items = list.as_strings().ok_or_else(|| {
                                     invalid(&message,
                                             &format!("When `{key}` is a list, every item is a string, like `{key}={{[\"First\", \"Second\"]}}`."))
                                 })?;
    if items.len() != pictures {
        return Err(invalid(&message,
                           &format!("`src` has {pictures} and `{key}` has {}. A list needs exactly one `{key}` for each picture, in the same order. To use one for all of them, write a string instead of a list.",
                                    items.len())));
    }
    Ok(Some(items))
}

/// Whichever of [`Image`] and [`ImageCarousel`] an `<Image>` is: a carousel when `src` is a list.
pub fn image_or_carousel_from_props(props: ConundrumObject,
                                    children: Option<Vec<ParsedElement>>,
                                    state: ArcState)
                                    -> ConundrumModalResult<ConundrumComponentType> {
    let Some(list) = props.get_array("src") else {
        return Image::from_props(props, children, state).map(ConundrumComponentType::Image);
    };
    let sources = list.as_strings()
                      .filter(|sources| !sources.is_empty() && sources.iter().all(|src| !src.trim().is_empty()))
                      .ok_or_else(|| {
                          invalid("Invalid Image src",
                                  "When `src` is a list it needs at least one picture, and every item is a string: a URL or an image in your library, like `src={[\"first\", \"second\"]}`.")
                      })?;
    let alts = list_for_each_picture(&props, "alt", sources.len())?;
    let captions = list_for_each_picture(&props, "caption", sources.len())?;

    if let [src] = sources.as_slice() {
        let set = |key: &str, value: &str| {
            let value = ConundrumLogicToken::String(ConundrumString(value.to_string()));
            props.data.insert(key.to_string(), ParsedElement::Logic(value));
        };
        set("src", src);
        if let Some(alts) = &alts {
            set("alt", &alts[0]);
        }
        if let Some(captions) = &captions {
            set("caption", &captions[0]);
        }
        return Image::from_props(props, children, state).map(ConundrumComponentType::Image);
    }

    let captions = match captions {
        Some(captions) => captions.into_iter()
                                  .map(|caption| ConundrumString(caption).to_children(Arc::clone(&state)))
                                  .collect::<ConundrumModalResult<Vec<Children>>>()?,
        None => Children::from_jsx_props_with_state(&props, "caption", Arc::clone(&state)).into_iter().collect(),
    };
    let shared_alt = ConundrumString::from_jsx_props(&props, "alt").ok();
    let slides: Vec<ImageCarouselSlide> =
        sources.into_iter()
               .enumerate()
               .map(|(i, src)| ImageCarouselSlide { src: ConundrumString(src),
                                                    alt: match &alts {
                                                        Some(alts) => Some(ConundrumString(alts[i].clone())),
                                                        None => shared_alt.clone(),
                                                    } })
               .collect();
    for slide in &slides {
        if is_library_asset_reference(&slide.src.0) {
            state.write_arc().data.add_asset(AssetType::Image, &slide.src.0);
        }
    }
    let figure_id = ConundrumString::from_jsx_props(&props, "id").ok();
    let figure_index = register_figure(&state, figure_id.as_ref().map(|id| id.0.as_str()));
    Ok(ConundrumComponentType::ImageCarousel(ImageCarousel { sizable: SizablePropsGroup::from_jsx_props(&props, "").ok(),
                                                             slides,
                                                             captions,
                                                             caption_left: ConundrumBoolean::from_jsx_props(&props, "captionLeft").ok(),
                                                             caption_right: ConundrumBoolean::from_jsx_props(&props, "captionRight").ok(),
                                                             cover: ConundrumBoolean::from_jsx_props(&props, "cover").ok(),
                                                             figure_id,
                                                             figure_index }))
}

impl ImageCarousel {
    pub fn is_block_level(&self) -> bool {
        !self.sizable.as_ref().is_some_and(|s| s.inline.is_some_and(|b| b.0))
    }

    /// The caption of the whole figure, and the caption of each slide. At most one of them has
    /// anything in it. For outputs that show every picture at once.
    pub fn render_captions(&self, res: &ArcState) -> ConundrumModalResult<(Option<String>, Vec<Option<String>>)> {
        let mut captions = self.captions
                               .iter()
                               .map(|caption| caption.render(Arc::clone(res)))
                               .collect::<ConundrumModalResult<Vec<String>>>()?;
        if captions.len() == self.slides.len() {
            let own = captions.into_iter().map(|caption| Some(caption).filter(|c| !c.trim().is_empty())).collect();
            return Ok((None, own));
        }
        Ok((captions.pop(), vec![None; self.slides.len()]))
    }
}

impl HtmlJsComponentResult for ImageCarousel {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let is_set = |property: &Option<ConundrumBoolean>| property.as_ref().is_some_and(|b| b.0);
        let mut captions = self.captions
                               .iter()
                               .map(|caption| {
                                   let caption = caption.render(Arc::clone(&res))?;
                                   Ok(figure_caption_html(self.figure_index, Some(&caption)).unwrap_or_default())
                               })
                               .collect::<ConundrumModalResult<Vec<String>>>()?;
        if captions.is_empty() {
            captions.extend(figure_caption_html(self.figure_index, None));
        }
        let templ =
            ImageCarouselHtmlTemplate { slides: self.slides
                                                    .iter()
                                                    .map(|slide| ImageCarouselSlideHtml {
                                                        src: image_html_src(&slide.src, &res),
                                                        alt: slide.alt.as_ref().map(|a| a.0.clone()).unwrap_or_default(),
                                                    })
                                                    .collect(),
                                        captions,
                                        sizable: self.sizable.clone().unwrap_or_default(),
                                        figure_id: self.figure_id.as_ref().map(|id| figure_dom_id(&id.0)),
                                        caption_left: is_set(&self.caption_left),
                                        caption_right: is_set(&self.caption_right),
                                        cover: is_set(&self.cover) };
        templ.render().map_err(|e| {
            eprintln!("Error: {:#?}", e);
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
        })
    }
}

impl MarkdownComponentResult for ImageCarousel {
    /// Every picture in order, each with its own caption, then the figure's.
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let (shared, own) = self.render_captions(&res)?;
        let mut blocks = Vec::new();
        for (slide, caption) in self.slides.iter().zip(own) {
            blocks.push(image_markdown(&slide.src, slide.alt.as_ref()));
            blocks.extend(caption.map(|caption| format!("_{}_", caption.trim())));
        }
        blocks.extend(figure_caption_text(self.figure_index, shared.as_deref(), true).map(|c| format!("_{c}_")));
        Ok(blocks.join("\n\n"))
    }
}

impl PlainTextComponentResult for ImageCarousel {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        let (shared, own) = self.render_captions(&res)?;
        let mut lines: Vec<String> = Vec::new();
        for (slide, caption) in self.slides.iter().zip(own) {
            let alt = slide.alt.as_ref().map(|a| a.0.trim().to_string()).unwrap_or_default();
            let caption = caption.map(|c| c.trim().to_string()).unwrap_or_default();
            let line = [alt, caption].into_iter().filter(|s| !s.is_empty()).collect::<Vec<String>>().join(" — ");
            // Pictures that share an `alt` don't need it repeated.
            if !line.is_empty() && lines.last() != Some(&line) {
                lines.push(line);
            }
        }
        lines.extend(figure_caption_text(self.figure_index, shared.as_deref(), false));
        Ok(lines.join("\n"))
    }
}

impl ConundrumComponentResult for ImageCarousel {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let (markdown, html) = {
            let state = res.read_arc();
            (state.targets_markdown(), state.targets_html_js())
        };
        if markdown {
            self.to_markdown(res)
        } else if html {
            self.to_html_js_component(res)
        } else {
            Ok(String::new())
        }
    }
}
