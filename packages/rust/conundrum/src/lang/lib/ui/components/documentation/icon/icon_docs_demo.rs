use askama::Template;
use serde::Serialize;
use std::sync::Arc;
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            attention::icon::supported_icon_names::SUPPORTED_ICONS,
            component_trait::ConundrumComponent,
            documentation::icon::{icon_data::IconData, icon_docs_html_templ::IconDocsHtmlTemplate},
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                parse_state::ConundrumCompileTarget,
            },
            traits::{
                conundrum_input::ArcState, conundrum_template::HTMLTemplatePossiblyRepresentable,
                fluster_component_result::ConundrumComponentResult, html_js_component_result::HtmlJsComponentResult,
                jsx_component_result::JsxComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::general::component_constants::{
        any_component_id::AnyComponentName, documentation_component_name::DocumentationComponentName,
    },
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// How many icons are shown before anything is searched for.
const INITIAL_ICON_COUNT: usize = 50;

/// This allows you to search the Lucide icons that components accept as an
/// `icon` property, but don't embed this directly. This is automatically
/// embedded in the docs container when you use the `Icon??` documentation flag.
#[typeshare]
#[derive(Debug, Serialize, serde::Deserialize, Clone)]
pub struct IconDocsDemo {}

impl MarkdownComponentResult for IconDocsDemo {
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(SUPPORTED_ICONS.iter().map(|icon| format!("- `{}`\n", icon)).collect())
    }
}

impl PlainTextComponentResult for IconDocsDemo {
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        let mut s = String::from("Icon names:\n");
        for icon in SUPPORTED_ICONS.iter() {
            s += format!("- \"{}\"\n", icon).as_str();
        }
        Ok(s)
    }
}

impl HTMLTemplatePossiblyRepresentable<IconDocsHtmlTemplate> for IconDocsDemo {
    fn to_template(&self, _: ArcState) -> ConundrumModalResult<IconDocsHtmlTemplate> {
        let items = SUPPORTED_ICONS.iter().take(INITIAL_ICON_COUNT).copied().map(IconData::from).collect();
        Ok(IconDocsHtmlTemplate { items })
    }
}

impl HtmlJsComponentResult for IconDocsDemo {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_template(Arc::clone(&res))?.render().map_err(|e| {
                  eprintln!("Error: {:#?}", e);
                  ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
              })
    }
}

impl JsxComponentResult for IconDocsDemo {
    fn to_jsx_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("<{} />", DocumentationComponentName::IconDocumentationDemo))
    }
}

impl ConundrumComponentResult for IconDocsDemo {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        if state.compile_target == ConundrumCompileTarget::PlainText {
            drop(state);
            self.to_plain_text(res)
        } else if state.targets_markdown() {
            drop(state);
            self.to_markdown(res)
        } else {
            drop(state);
            self.to_jsx_component(res)
        }
    }
}

impl ConundrumComponent for IconDocsDemo {
    fn from_props(_: ConundrumObject, _: Option<Vec<ParsedElement>>, _: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        Ok(IconDocsDemo {})
    }

    fn get_component_id() -> AnyComponentName {
        AnyComponentName::Docs(DocumentationComponentName::IconDocumentationDemo)
    }
}
