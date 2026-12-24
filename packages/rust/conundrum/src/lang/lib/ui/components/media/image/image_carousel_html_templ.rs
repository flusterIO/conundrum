use askama::Template;
use tw_merge::*;

use crate::{
    lang::lib::ui::shared_props::{
        sizable::{SizablePropsGroup, SizablePropsOutputTarget},
        sizable_option::SizableOption,
    },
    parsers::conundrum::logic::string::conundrum_string::ConundrumString,
};

/// ## Template (HTML)
///
/// `<cdrm-image-carousel>` (`conundrum_ts/src/web_components/image/carousel`) shows one picture at
/// a time. Everything is inside it as ordinary elements, so a page that doesn't register it still
/// shows every picture, then the captions.
///
/// ```askama
/// <cdrm-image-carousel
/// {% if let Some(figure_id) = figure_id %}id="{{figure_id}}"{% endif %}
/// class="{{self.classes() | safe}}"
/// {% if let Some(height) = self.height() %}style="--cdrm-carousel-height:{{height}}"{% endif %}
/// {% if self.cover %}data-cover{% endif %}
/// >
/// {% for slide in slides %}<img class="cdrm-carousel-image" src="{{slide.src}}" alt="{{slide.alt}}" />{% endfor %}
/// {% for caption in captions %}<span slot="caption" class="cdrm-image-caption block w-full text-sm {{self.caption_alignment_class()}}">{{caption | safe}}</span>{% endfor %}
/// </cdrm-image-carousel>
/// ```
#[derive(Template)]
#[template(in_doc = true, ext = "html")]
pub struct ImageCarouselHtmlTemplate {
    pub slides: Vec<ImageCarouselSlideHtml>,
    /// The rendered captions: none, one for every picture, or one for each.
    pub captions: Vec<String>,
    pub sizable: SizablePropsGroup,
    /// The DOM id of a numbered figure, for `FigRef` links.
    pub figure_id: Option<String>,
    pub caption_left: bool,
    pub caption_right: bool,
    pub cover: bool,
}

pub struct ImageCarouselSlideHtml {
    pub src: ConundrumString,
    pub alt: String,
}

impl ImageCarouselHtmlTemplate {
    /// The height is the frame's ([`Self::height`]), not the whole carousel's, which has a caption
    /// too. `cdrmxHeight` is the whole carousel's, as it is a figure's.
    fn classes(&self) -> String {
        let sizable = SizablePropsGroup { height: None,
                                          max_height: None,
                                          ..self.sizable.clone() };
        let slide_height =
            self.sizable.cdrmx_height.as_ref().map(|height| format!("cdrmx-h-{height}")).unwrap_or_default();
        tw_merge!("cdrm-image-carousel", sizable.as_class(SizablePropsOutputTarget::ImageParent), slide_height)
    }

    /// The frame's height, from `height` or `maxHeight`, on the scale in `SizablePropsGroup`. It
    /// has one height for every picture, so the page doesn't move as they change. The web component
    /// has a default.
    fn height(&self) -> Option<&'static str> {
        match self.sizable.height.as_ref().or(self.sizable.max_height.as_ref())? {
            SizableOption::None => Some("min(32px,90vh)"),
            SizableOption::Small => Some("min(128px,90vh)"),
            SizableOption::Smedium => Some("min(192px,90vh)"),
            SizableOption::Medium => Some("min(288px,90vh)"),
            SizableOption::Large => Some("min(432px,90vh)"),
            SizableOption::Xl => Some("min(640px,90vh)"),
            SizableOption::Xxl => Some("min(896px,90vh)"),
            SizableOption::Full => Some("90vh"),
            SizableOption::Fit => None,
        }
    }

    fn caption_alignment_class(&self) -> &'static str {
        if self.caption_left {
            "text-left"
        } else if self.caption_right {
            "text-right"
        } else {
            "text-center"
        }
    }
}
