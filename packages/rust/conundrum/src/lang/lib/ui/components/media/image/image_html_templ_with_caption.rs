use crate::lang::lib::ui::{
    components::media::image::image_html_templ::ImageHtmlTemplate, shared_props::sizable::SizablePropsGroup,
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
/// <img
/// src="{{self.img_templ.src | safe}}"
/// class="{{tw_merge!("cdrm-image max-h-full max-w-full w-full h-auto object-contain", self.sizable.as_class(crate::lang::lib::ui::shared_props::sizable::SizablePropsOutputTarget::ImageNested), match self.cover {
/// true => "object-cover",
/// false => "object-contain"
/// }) | safe}}"
/// id="{{self.img_templ.id | safe}}"
/// ></img>
/// <div class="cdrm-image-caption w-full text-sm {{self.get_caption_text_alignment_class()}} [&>img]:w-full [&>img]:h-auto">
/// {{caption | safe}}
/// </div>
/// </div>
/// ```
#[derive(Template)]
#[template(in_doc = true, ext = "html")]
pub struct ImageHtmlTemplateWithCaption {
    pub img_templ: ImageHtmlTemplate,
    pub sizable: SizablePropsGroup,
    /// The rendered caption, with its `Figure n` label when the image is a numbered figure.
    pub caption: String,
    /// The DOM id of a numbered figure, for `FigRef` links.
    pub figure_id: Option<String>,
    pub caption_left: bool,
    pub caption_right: bool,
    pub cover: bool,
}

impl ImageHtmlTemplateWithCaption {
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
