use askama::Template;
use tw_merge::*;

use crate::{
    lang::lib::ui::shared_props::sizable::SizablePropsGroup, output::html::dom::dom_id::DOMId,
    parsers::conundrum::logic::string::conundrum_string::ConundrumString,
};

/// ## Template (HTML)
///
/// `<cdrm-image>` (`conundrum_ts/src/web_components/image`) opens the picture when it's clicked. It
/// adds no box of its own here, so the `<img>` is laid out as if it weren't there. With a title or a
/// caption it's the figure instead: see [`ImageHtmlTemplateWithCaption`].
///
/// [`ImageHtmlTemplateWithCaption`]: super::image_html_templ_with_caption::ImageHtmlTemplateWithCaption
///
/// ```askama
/// <cdrm-image style="display:contents"><img
/// src="{{src}}"
/// {% if let Some(alt) = alt %}alt="{{alt}}"{% endif %}
/// class="{{tw_merge!("cdrm-image max-h-full max-w-full", self.default_height_class(), self.sizable.as_class(crate::lang::lib::ui::shared_props::sizable::SizablePropsOutputTarget::Image), self.get_object_fit_class()) | safe}}"
/// id="{{id | safe}}"
/// /></cdrm-image>
/// ```
#[derive(Template)]
#[template(in_doc = true, ext = "html")]
pub struct ImageHtmlTemplate {
    pub id: DOMId,
    pub sizable: SizablePropsGroup,
    pub src: ConundrumString,
    pub alt: Option<ConundrumString>,
    pub contain: bool,
    pub cover: bool,
    /// The size is the component's own default, for notes. See [`Self::default_height_class`].
    pub uses_default_height: bool,
}

impl ImageHtmlTemplate {
    /// A name, without styles of its own, for the presentation stylesheet (`cdrmx_presentation.scss`)
    /// to find a height the user didn't choose: a slide has its own default.
    pub fn default_height_class(&self) -> &'static str {
        if self.uses_default_height { "cdrm-default-height" } else { "" }
    }

    pub fn get_object_fit_class(&self) -> String {
        if self.contain {
            String::from("object-contain")
        } else if self.cover {
            String::from("object-cover")
        } else {
            String::from("")
        }
    }
}
