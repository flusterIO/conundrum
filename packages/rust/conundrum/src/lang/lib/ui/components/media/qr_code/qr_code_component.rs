use std::sync::Arc;

use askama::Template;
use base64::{Engine, engine::general_purpose::STANDARD};
use qrcode::{EcLevel, QrCode, render::svg};
use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{component_trait::ConundrumComponent, media::qr_code::qr_code_html_templ::QrCodeHtmlTemplate},
            shared_props::sizable::SizablePropsGroup,
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
        },
        runtime::{
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                parse_state::ParseState,
            },
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::general::component_constants::{
        any_component_id::AnyComponentName, component_names::EmbeddableComponentName,
    },
    parsers::conundrum::logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
};

/// ## QRCode
///
/// Shows any text as a QR code.
///
/// The code is drawn when the note is compiled, as an SVG inside the `src` of an `<img>`, so it
/// needs no network and stays sharp at every size. It takes the sizable properties and follows an
/// image's rules for them, but doesn't open when it's clicked.
///
/// The full user-facing documentation lives in `embedded/component_docs/qr-code-full.mdx` and is
/// registered through [`qr_code_component_config`](super::qr_code_config::qr_code_component_config).
///
/// ### Properties
///
/// - `value`: the text in the code, exactly as written.
/// - `alt` (optional): describes the code for screen readers. Defaults to `QR code: ` and the value.
/// - The sizable properties.
///
/// ### Example
///
/// ```tsx
/// <QRCode value="https://flusterapp.com" width="small" />
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QrCodeComponent {
    /// The text in the code. Empty when the note doesn't give any.
    pub value: ConundrumString,
    pub alt: Option<ConundrumString>,
    pub sizable: Option<SizablePropsGroup>,
}

impl QrCodeComponent {
    /// The least the picture's own width can be, in pixels. It's rounded up so that every square is
    /// a whole number of pixels. This is how large a code is when the user gives no size.
    const MIN_WIDTH: u32 = 256;

    /// The code as an SVG, or why there isn't one. It's always black on white with the empty border
    /// scanners need, in dark mode too: many can't read a light code on a dark background.
    pub fn to_svg(&self) -> Result<String, String> {
        if self.value.0.is_empty() {
            return Err("Say what the code should contain with its `value`, like `<QRCode value=\"https://flusterapp.com\" />`.".to_string());
        }
        // Medium error correction is the usual choice. The lowest level fits more text.
        let code = QrCode::with_error_correction_level(&self.value.0, EcLevel::M)
            .or_else(|_| QrCode::with_error_correction_level(&self.value.0, EcLevel::L))
            .map_err(|_| {
                format!("This `value` is too long for a QR code: it's {} bytes, and a code holds about 2,900. Shorten it, or link to the text instead.",
                        self.value.0.len())
            })?;
        Ok(code.render::<svg::Color>().min_dimensions(Self::MIN_WIDTH, Self::MIN_WIDTH).build())
    }

    /// The code's description for screen readers.
    pub fn label(&self) -> String {
        match &self.alt {
            Some(alt) => alt.0.clone(),
            None => format!("QR code: {}", self.value.0),
        }
    }
}

impl HtmlJsComponentResult for QrCodeComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let svg = match self.to_svg() {
            Ok(svg) => svg,
            Err(problem) => {
                let mut warning = ConundrumError::from_msg_and_details("QRCode", &problem);
                warning.purpose = Some(ConundrumErrorPurpose::Warn);
                ParseState::report_warning(&res, warning);
                // A `<span>`, since a code can be in a paragraph.
                return Ok(String::from(r#"<span class="cdrm-qr-code-missing not-prose block my-4 px-3 py-2 rounded-lg border text-sm text-fd-muted-foreground">QR code</span>"#));
            }
        };
        let templ = QrCodeHtmlTemplate { src: format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg)),
                                         alt: self.label(),
                                         sizable: self.sizable.clone().unwrap_or_default() };
        templ.render().map_err(|e| {
                          eprintln!("Error: {:#?}", e);
                          ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                      })
    }
}

impl PlainTextComponentResult for QrCodeComponent {
    /// What the code says, which is more use as text than its `alt`.
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(self.value.0.clone())
    }
}

impl MarkdownComponentResult for QrCodeComponent {
    /// What the code says: a link for a web address, and otherwise code, so that nothing in it is
    /// read as Markdown.
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        let value = &self.value.0;
        if value.is_empty() {
            return Ok(String::new());
        }
        let is_web_address = (value.starts_with("https://") || value.starts_with("http://"))
                             && !value.contains(|c: char| c.is_whitespace() || c == '<' || c == '>');
        if is_web_address {
            return Ok(format!("<{}>", value));
        }
        // The fence has to be longer than any run of backticks inside it.
        let longest_run = value.split(|c: char| c != '`').map(str::len).max().unwrap_or(0);
        if value.contains('\n') {
            let fence = "`".repeat((longest_run + 1).max(3));
            return Ok(format!("\n\n{}\n{}\n{}\n\n", fence, value, fence));
        }
        let fence = "`".repeat(longest_run + 1);
        let space = if longest_run > 0 { " " } else { "" };
        Ok(format!("{}{}{}{}{}", fence, space, value, space, fence))
    }
}

impl ConundrumComponentResult for QrCodeComponent {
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

impl ConundrumComponent for QrCodeComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::QrCode)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, _: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        // A `value` that isn't a string is an error. Without one there's a warning when it's shown.
        let value = if props.data.contains_key("value") {
            ConundrumString::from_jsx_props(&props, "value")?
        } else {
            ConundrumString::default()
        };
        Ok(QrCodeComponent { value,
                             alt: ConundrumString::from_jsx_props(&props, "alt").ok(),
                             sizable: SizablePropsGroup::from_jsx_props(&props, "").ok() })
    }
}
