use std::sync::Arc;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::shared::traits::from_with_state::FromWithState,
        lib::ui::{
            components::{
                component_trait::ConundrumComponent,
                media::{image::image::Image, page_number::page_number_from_props},
            },
            shared_props::sizable_option::SizableOption,
        },
        runtime::{
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::ConundrumModalResult,
                parse_state::ParseState,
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
        parsing_result::asset_reference_result::AssetType,
    },
    parsers::conundrum::{
        logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
        rhai::rhai_value_format::escape_html,
    },
};

/// ## PDF
///
/// Shows one page of a PDF in the host's library as an image.
///
/// The compiler never sees the PDF. It writes the page's URL in the host's asset library, and the
/// host draws the page when the browser asks for it (see `docs/provider_api.md`):
///
/// ```text
/// <base>pdf-image/<id>/<page>
/// ```
///
/// The host answers with a picture, never the PDF itself. `PDF` is an [`Image`] with that URL, so
/// everything built around images applies to it too.
///
/// The full user-facing documentation lives in `embedded/component_docs/pdf-full.mdx` and is
/// registered through [`pdf_component_config`](super::pdf_config::pdf_component_config).
///
/// ### Properties
///
/// - `id`: the PDF's id in the library, or the citation key of the bibliography entry it's for.
/// - `page` (optional): the page's position in the PDF, from 1. Defaults to 1.
/// - `title` (optional): shown above the page, and its description for screen readers.
/// - `caption` (optional): shown below the page.
/// - Every other property of [`Image`] except `src`: `alt`, `captionLeft`, `captionRight`, `cover`,
///   `contain` and the sizable properties. They're read by `Image` itself. An image's `id` makes it
///   a numbered figure, but here `id` names the PDF, so a page is never numbered.
///
/// In a note a page is as wide as its picture and at most `maxHeight="large"` tall, unless it's
/// given another size. On a slide it's as large as fits, like any image.
///
/// ### Example
///
/// ```tsx
/// <PDF id="einstein-1905" page={3} caption="The two postulates." />
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PdfComponent {
    /// The PDF, as the note names it. Empty when the note doesn't.
    pub pdf_id: String,
    /// The page's position in the PDF, from 1.
    pub page: u32,
    /// Why the page can't be shown, when its URL couldn't be made.
    pub problem: Option<String>,
    /// The image the page is shown with. Its `src` is empty when there's a `problem`.
    pub image: Image,
}

impl PdfComponent {
    /// The tallest a page is in a note when the user gives no size. Larger than `Paper`'s: a page of
    /// print is harder to read when it's small.
    const DEFAULT_MAX_HEIGHT: SizableOption = SizableOption::Large;

    /// The page's URL in the host's asset library, or why there isn't one.
    fn asset_url(state: &ArcState, pdf_id: &str, page: u32) -> Result<String, String> {
        if pdf_id.is_empty() {
            return Err("Say which PDF to show with its id from your library, like `<PDF id=\"einstein-1905\" page={3} />`.".to_string());
        }
        state.read_arc()
             .ui_params
             .asset_url("pdf-image", &format!("{}/{}", pdf_id, page))
             .ok_or_else(|| "PDF needs an app with a library of PDFs, like Fluster.".to_string())
    }

    fn page_label(pdf_id: &str, page: u32) -> String {
        if pdf_id.is_empty() { format!("PDF, page {}", page) } else { format!("{}, page {}", pdf_id, page) }
    }

    /// The title, or which page this is.
    pub fn label(&self) -> String {
        self.image
            .title
            .as_ref()
            .map(|title| title.0.clone())
            .unwrap_or_else(|| Self::page_label(&self.pdf_id, self.page))
    }
}

impl HtmlJsComponentResult for PdfComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let Some(problem) = &self.problem else {
            return self.image.to_html_js_component(res);
        };
        let mut warning = ConundrumError::from_msg_and_details("PDF", problem);
        warning.purpose = Some(ConundrumErrorPurpose::Warn);
        ParseState::report_warning(&res, warning);
        Ok(format!(r#"<div class="cdrm-pdf-missing not-prose my-4 px-3 py-2 rounded-lg border text-sm text-fd-muted-foreground">{}</div>"#,
                   escape_html(&self.label())))
    }
}

impl PlainTextComponentResult for PdfComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.image.to_plain_text(res)
    }
}

impl MarkdownComponentResult for PdfComponent {
    /// The label and caption: the page's URL only works inside the host.
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut out = format!("📄 {}", self.label());
        if let Some(caption) = self.image.caption_text(res, true)?.filter(|caption| !caption.trim().is_empty()) {
            out += &format!("\n\n_{}_", caption.trim());
        }
        Ok(out)
    }
}

impl ConundrumComponent for PdfComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Pdf)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let text = |key: &str| {
            props.get_string(key, None).ok().map(|s| s.0.trim().to_string()).filter(|s| !s.is_empty())
        };
        let page = page_number_from_props(&props, "PDF")?;
        let pdf_id = text("id").unwrap_or_default();
        let title = text("title");
        let (src, problem) = match Self::asset_url(&state, &pdf_id, page) {
            Ok(url) => (url, None),
            Err(problem) => (String::new(), Some(problem)),
        };
        // `add_asset` ignores an empty id.
        state.write_arc().data.add_asset(AssetType::Pdf, &pdf_id);
        // Image would take `id` for a figure's.
        let mut props = props;
        props.data.remove("id");
        let mut image = Image::from_with_state(props, state)?;
        image.src = ConundrumString(src);
        image.title = title.map(ConundrumString);
        image.alt = image.alt.or_else(|| image.title.clone()).or_else(|| Some(ConundrumString(Self::page_label(&pdf_id, page))));
        image.uses_default_height =
            image.sizable.get_or_insert_default().fit_picture_by_default(Self::DEFAULT_MAX_HEIGHT);
        Ok(PdfComponent { pdf_id, page, problem, image })
    }
}

impl ConundrumComponentResult for PdfComponent {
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
