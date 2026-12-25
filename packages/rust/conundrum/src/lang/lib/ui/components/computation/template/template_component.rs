use std::sync::Arc;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    ecosystem::templates::{
        template_data::{map_to_json, object_to_json},
        template_provider::{FilledTemplate, TemplateProviderError, template_provider},
    },
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::{
            shared::traits::from_with_state::FromWithState,
            ui::{components::component_trait::ConundrumComponent, ui_types::children::Children},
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
    output::general::component_constants::{
        any_component_id::AnyComponentName, component_names::EmbeddableComponentName,
    },
    parsers::conundrum::{
        logic::{object::object::ConundrumObject, token::ConundrumLogicToken},
        rhai::rhai_value_format::escape_html,
    },
};

/// ## Template
///
/// Puts one of the user's templates in the note. The host fills it in
/// (`ecosystem::templates::template_provider`), and the result is read as if it were written in the
/// note: its `<Logic>` blocks see the ones above it, and its equations are numbered with the rest.
///
/// ### Properties
///
/// - `id`: which template.
/// - `data` (optional): a Rhai map to fill it in with, like `data={#{ name: "steel", runs: t }}`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TemplateComponent {
    pub id: String,
    /// The template's content, filled in. Empty when there's a `problem`.
    pub children: Children,
    /// Why the template can't be shown.
    pub problem: Option<String>,
    /// Something to tell the note's author, though the template shows.
    pub warning: Option<String>,
}

impl TemplateComponent {
    const DATA_HINT: &str = "`data` is a map, like `data={#{ name: \"steel\", speed: 9.8 }}`.";

    fn filled(id: &str, props: &ConundrumObject, state: &ArcState) -> Result<FilledTemplate, String> {
        if id.is_empty() {
            return Err("Say which template to show, like `<Template id=\"lab-report\" />`.".to_string());
        }
        // Checked first: a template that shows itself would never end.
        if state.read_arc().template_stack.iter().any(|open| open == id) {
            return Err(format!("The template `{id}` shows itself, so it would never end."));
        }
        let data = Self::data(props, state)?;
        let provider = template_provider().ok_or("Template needs an app with templates, like Fluster.")?;
        match provider.fill(id.to_string(), data) {
            Ok(Some(filled)) => Ok(filled),
            Ok(None) => Err(format!("There's no template with the id `{id}`.")),
            Err(TemplateProviderError::Failed { message }) => Err(message),
        }
    }

    /// `data` as a JSON object, with the variables of the `<Logic>` blocks above in scope.
    fn data(props: &ConundrumObject, state: &ArcState) -> Result<String, String> {
        // Copied out: nothing is held while Rhai runs.
        let token = match props.data.get("data").map(|value| value.value().clone()) {
            None => return Ok("{}".to_string()),
            Some(ParsedElement::Logic(token)) => token,
            Some(_) => return Err(Self::DATA_HINT.to_string()),
        };
        let json = match token {
            ConundrumLogicToken::Object(object) => object_to_json(&object),
            // Properties can't hold every value a template can, like a table.
            ConundrumLogicToken::Expression(expression) => {
                let runtime = state.read_arc().logic.clone();
                let value = runtime.eval_expression(&expression.source)?;
                map_to_json(&value).ok_or(Self::DATA_HINT)?
            }
            _ => return Err(Self::DATA_HINT.to_string()),
        };
        Ok(json.to_string())
    }

    /// Reads the filled in template where the component is.
    fn read(id: &str, text: &str, state: &ArcState) -> Result<Children, String> {
        state.write_arc().template_stack.push(id.to_string());
        let children = Children::from_with_state(text.trim_end(), Arc::clone(state));
        state.write_arc().template_stack.pop();
        children.map_err(|_| format!("The template `{id}` couldn't be read."))
    }

    /// One line of text stays in the line it's written in.
    pub fn is_block_level(&self) -> bool {
        self.problem.is_some() || !self.children.is_all_inline()
    }

    /// Tells the note's author what's wrong. Gives what to say in the template's place, if it can't
    /// be shown.
    pub fn report(&self, res: &ArcState) -> Option<String> {
        for details in self.problem.iter().chain(self.warning.iter()) {
            let mut warning = ConundrumError::from_msg_and_details("Template", details);
            warning.purpose = Some(ConundrumErrorPurpose::Warn);
            ParseState::report_warning(res, warning);
        }
        self.problem.as_ref().map(|problem| format!("Template: {problem}"))
    }
}

impl HtmlJsComponentResult for TemplateComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self.report(&res) {
            Some(problem) => Ok(format!(r#"<div class="cdrm-template-missing not-prose my-4 px-3 py-2 rounded-lg border text-sm text-fd-muted-foreground">{}</div>"#,
                                        escape_html(&problem))),
            None => self.children.render(res),
        }
    }
}

impl PlainTextComponentResult for TemplateComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self.report(&res) {
            Some(problem) => Ok(problem),
            None => self.children.render(res),
        }
    }
}

impl MarkdownComponentResult for TemplateComponent {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_plain_text(res)
    }
}

impl ConundrumComponentResult for TemplateComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let html = res.read_arc().targets_html_js();
        if html { self.to_html_js_component(res) } else { self.to_plain_text(res) }
    }
}

impl ConundrumComponent for TemplateComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Template)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let id = props.get_string("id", None).map(|s| s.0.trim().to_string()).unwrap_or_default();
        let read = Self::filled(&id, &props, &state).and_then(|filled| {
                                                         Ok((Self::read(&id, &filled.text, &state)?, filled.warning))
                                                     });
        Ok(match read {
            Ok((children, warning)) => TemplateComponent { id,
                                                           children,
                                                           problem: None,
                                                           warning },
            Err(problem) => TemplateComponent { id,
                                                children: Children::new_empty(),
                                                problem: Some(problem),
                                                warning: None },
        })
    }
}
