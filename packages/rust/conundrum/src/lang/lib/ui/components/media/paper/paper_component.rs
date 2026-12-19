use std::sync::Arc;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::shared::traits::from_with_state::FromWithState,
        lib::ui::{
            components::{component_trait::ConundrumComponent, media::image::image::Image},
            shared_props::sizable_option::SizableOption,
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
    parsers::conundrum::{
        logic::{
            number::conundrum_number::ConundrumNumber, object::object::ConundrumObject,
            string::conundrum_string::ConundrumString,
        },
        rhai::rhai_value_format::escape_html,
    },
};

/// ## Paper
///
/// Embeds a page of a note's paper (the handwriting and sketches drawn in Fluster) as an image.
///
/// The compiler never sees the drawing. It writes the page's URL in the host's asset library, and
/// the host draws the page when the browser asks for it (see `docs/provider_api.md`):
///
/// ```text
/// <base>paper/<note>/<page>?appearance=<light|dark>
/// ```
///
/// `Paper` is an [`Image`] with that URL, so everything built around images applies to it too.
///
/// The full user-facing documentation lives in `embedded/component_docs/paper-full.mdx` and is
/// registered through [`paper_component_config`](super::paper_config::paper_component_config).
///
/// ### Properties
///
/// - `note` (optional): the `id` in the front matter of the note whose paper to show. Defaults to
///   the note being compiled.
/// - `page` (optional): the page's number, from 1. Defaults to 1.
/// - `title` (optional): shown above the page, and its description for screen readers.
/// - `caption` (optional): shown below the page.
/// - Every other property of [`Image`] except `src`: `alt`, `id`, `captionLeft`, `captionRight`,
///   `cover`, `contain` and the sizable properties. They're read by `Image` itself.
///
/// In a note a page is as wide as its picture and at most `maxHeight="medium"` tall, unless it's
/// given another size. On a slide it's as large as fits, like any image.
///
/// ### Example
///
/// ```tsx
/// <Paper note="free-body-diagrams" page={2} title="Block on a ramp" maxWidth="large" />
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaperComponent {
    /// The page's number, from 1.
    pub page: u32,
    /// Why the page can't be shown, when its URL couldn't be made.
    pub problem: Option<String>,
    /// The image the page is shown with. Its `src` is empty when there's a `problem`.
    pub image: Image,
}

impl PaperComponent {
    /// The tallest a page is in a note when the user gives no size.
    const DEFAULT_MAX_HEIGHT: SizableOption = SizableOption::Medium;

    /// The page's URL in the host's asset library, or why there isn't one.
    fn asset_url(state: &ArcState, note: Option<String>, page: u32) -> Result<String, String> {
        let state = state.read_arc();
        // The note being compiled: by the host's own id, or its front matter when compiled without one.
        let note = note.or_else(|| state.note_id.clone().filter(|id| !id.trim().is_empty()))
                       .or_else(|| state.data.front_matter.as_ref().and_then(|f| f.user_defined_id.clone()))
                       .ok_or("This note has no id, so its paper can't be found. Add an `id` to its front matter, or name a note with `note=\"…\"`.")?;
        let url = state.ui_params
                       .asset_url("paper", &format!("{}/{}", note.trim(), page))
                       .ok_or("Paper needs an app with a library of notes, like Fluster.")?;
        let appearance = if state.ui_params.dark_mode { "dark" } else { "light" };
        Ok(format!("{}?appearance={}", url, appearance))
    }

    /// The `page` property: a whole number from 1, which is also the default.
    fn page_from_props(props: &ConundrumObject) -> ConundrumModalResult<u32> {
        if !props.data.contains_key("page") {
            return Ok(1);
        }
        match props.get_number("page", None) {
            Ok(ConundrumNumber::Int(n)) => u32::try_from(n.0).ok().filter(|page| *page >= 1),
            _ => None,
        }.ok_or_else(|| {
             ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                 "Invalid paper page",
                 "`page` is a whole number, and the first page is 1, like `page={2}`.",
             )))
         })
    }

    fn page_label(page: u32) -> String {
        format!("Paper, page {}", page)
    }

    /// The title, or which page this is.
    pub fn label(&self) -> String {
        self.image.title.as_ref().map(|title| title.0.clone()).unwrap_or_else(|| Self::page_label(self.page))
    }
}

impl HtmlJsComponentResult for PaperComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let Some(problem) = &self.problem else {
            return self.image.to_html_js_component(res);
        };
        let mut warning = ConundrumError::from_msg_and_details("Paper", problem);
        warning.purpose = Some(ConundrumErrorPurpose::Warn);
        ParseState::report_warning(&res, warning);
        Ok(format!(r#"<div class="cdrm-paper-missing not-prose my-4 px-3 py-2 rounded-lg border text-sm text-fd-muted-foreground">{}</div>"#,
                   escape_html(&self.label())))
    }
}

impl PlainTextComponentResult for PaperComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.image.to_plain_text(res)
    }
}

impl MarkdownComponentResult for PaperComponent {
    /// The label and caption: the page's URL only works inside the host.
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut out = format!("✏️ {}", self.label());
        if let Some(caption) = self.image.caption_text(res, true)?.filter(|caption| !caption.trim().is_empty()) {
            out += &format!("\n\n_{}_", caption.trim());
        }
        Ok(out)
    }
}

impl ConundrumComponent for PaperComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Paper)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let text = |key: &str| {
            props.get_string(key, None).ok().map(|s| s.0.trim().to_string()).filter(|s| !s.is_empty())
        };
        let page = Self::page_from_props(&props)?;
        let title = text("title");
        let (src, problem) = match Self::asset_url(&state, text("note"), page) {
            Ok(url) => (url, None),
            Err(problem) => (String::new(), Some(problem)),
        };
        let mut image = Image::from_with_state(props, state)?;
        image.src = ConundrumString(src);
        image.title = title.map(ConundrumString);
        image.alt = image.alt.or_else(|| image.title.clone()).or_else(|| Some(ConundrumString(Self::page_label(page))));
        image.uses_default_height =
            image.sizable.get_or_insert_default().fit_picture_by_default(Self::DEFAULT_MAX_HEIGHT);
        Ok(PaperComponent { page, problem, image })
    }
}

impl ConundrumComponentResult for PaperComponent {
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
