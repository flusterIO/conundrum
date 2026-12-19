use crate::{
    lang::lib::ui::{
        components::media::image::image_html_templ::ImageHtmlTemplate, shared_props::sizable::SizablePropsGroup,
    },
    parsers::conundrum::logic::string::conundrum_string::ConundrumString,
};
use askama::Template;
use tw_merge::*;

/// ## Template (HTML)
///
/// ```askama
/// <div
/// {% if let Some(figure_id) = figure_id %}id="{{figure_id}}"{% endif %}
/// class="{{tw_merge!("cdrm-image-figure w-fit flex flex-col justify-center items-center gap-y-2 overflow-hidden", self.sizable.as_class(crate::lang::lib::ui::shared_props::sizable::SizablePropsOutputTarget::ImageParent)) | safe}}"
/// >
/// {% if let Some(title) = title %}<div class="cdrm-image-title {{self.text_width_class()}} text-center font-semibold">{{title}}</div>{% endif %}
/// <img
/// src="{{self.img_templ.src | safe}}"
/// {% if let Some(alt) = self.img_templ.alt %}alt="{{alt}}"{% endif %}
/// class="{{tw_merge!("cdrm-image max-h-full max-w-full w-full h-auto object-contain", self.img_templ.default_height_class(), self.sizable.as_class(crate::lang::lib::ui::shared_props::sizable::SizablePropsOutputTarget::ImageNested), match self.cover {
/// true => "object-cover",
/// false => "object-contain"
/// }) | safe}}"
/// id="{{self.img_templ.id | safe}}"
/// ></img>
/// {% if let Some(caption) = caption %}
/// <div class="cdrm-image-caption {{self.text_width_class()}} text-sm {{self.get_caption_text_alignment_class()}} [&>img]:w-full [&>img]:h-auto">
/// {{caption | safe}}
/// </div>
/// {% endif %}
/// </div>
/// ```
#[derive(Template)]
#[template(in_doc = true, ext = "html")]
pub struct ImageHtmlTemplateWithCaption {
    pub img_templ: ImageHtmlTemplate,
    pub sizable: SizablePropsGroup,
    /// Shown above the image, as plain text.
    pub title: Option<ConundrumString>,
    /// The rendered caption, with its `Figure n` label when the image is a numbered figure.
    pub caption: Option<String>,
    /// The DOM id of a numbered figure, for `FigRef` links.
    pub figure_id: Option<String>,
    pub caption_left: bool,
    pub caption_right: bool,
    pub cover: bool,
}

impl ImageHtmlTemplateWithCaption {
    /// The width of the title and caption. In a figure that fits its picture they take up no width
    /// of their own, then fill the figure, so long text wraps instead of making the figure wider.
    pub fn text_width_class(&self) -> &'static str {
        if self.sizable.fits_picture() { "w-0 min-w-full" } else { "w-full" }
    }

    pub fn get_caption_text_alignment_class(&self) -> String {
        if self.caption_left {
            String::from("text-left")
        } else if self.caption_right {
            String::from("text-right")
        } else {
            String::from("text-center")
        }
    }
}
