use askama::Template;
use tw_merge::*;

use crate::lang::lib::ui::shared_props::sizable::SizablePropsGroup;

/// ## Template (HTML)
///
/// The same `<img>`, with the same classes, as [`ImageHtmlTemplate`], so a QR code is sized and
/// placed like an image, in notes and on slides. It isn't inside a `<cdrm-image>`, which is what
/// opens a picture when it's clicked.
///
/// [`ImageHtmlTemplate`]: crate::lang::lib::ui::components::media::image::image_html_templ::ImageHtmlTemplate
///
/// ```askama
/// <img
/// src="{{src}}"
/// alt="{{alt}}"
/// class="{{tw_merge!("cdrm-image cdrm-qr-code max-h-full max-w-full", self.sizable.as_class(crate::lang::lib::ui::shared_props::sizable::SizablePropsOutputTarget::Image)) | safe}}"
/// />
/// ```
#[derive(Template)]
#[template(in_doc = true, ext = "html")]
pub struct QrCodeHtmlTemplate {
    /// The picture, as a `data:` URL.
    pub src: String,
    pub alt: String,
    pub sizable: SizablePropsGroup,
}
