//! `<Logic>`: a cell of Rhai code that renders its result, Jupyter style.
//!
//! ```conundrum
//! <Logic render="all">
//! fn square(x) { x * x }
//! print(square(3));
//! square(4)
//! </Logic>
//! ```

use std::{str::FromStr, sync::Arc};

use serde::{Deserialize, Serialize};
use winnow::{
    Parser,
    combinator::peek,
    error::ErrMode,
    stream::Stream,
    token::{literal, one_of, take_until},
};

use crate::{
    lang::runtime::{
        state::{
            conundrum_error::ConundrumError,
            conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            parse_state::ConundrumModifier,
        },
        traits::{
            conundrum_input::{ArcState, ConundrumInput},
            html_js_component_result::HtmlJsComponentResult,
        },
    },
    output::html::dom::dom_id::DOMId,
    parsers::{
        conundrum::{
            logic::object::object::ConundrumObject,
            rhai::logic_runtime::{LogicOutcome, LogicRuntime},
        },
        markdown::code_block::{code_block_model::GeneralCodeBlock, supported_languages::SupportedCodeBlockSyntax},
        react::parser_components::jsx_properties::any_jsx_property::jsx_properties_string,
    },
};

/// How a `<Logic>` block shows itself.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogicRenderMode {
    /// The block's final value. The default.
    #[default]
    Last,
    /// Everything printed, then the final value.
    All,
    /// The source, as a code block.
    Code,
    /// The source, then the final value.
    Both,
}

impl FromStr for LogicRenderMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "last" | "" => Ok(LogicRenderMode::Last),
            "all" => Ok(LogicRenderMode::All),
            "code" => Ok(LogicRenderMode::Code),
            "both" => Ok(LogicRenderMode::Both),
            other => Err(format!("`render` can be \"last\", \"all\", \"code\" or \"both\", not \"{}\".", other)),
        }
    }
}

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogicBlock {
    /// The Rhai source, with common indentation removed.
    pub code: String,
    pub render: LogicRenderMode,
    pub inline: bool,
    /// A problem with the block's properties, shown instead of the block.
    pub prop_error: Option<String>,
    /// DOM id for the code block, when the source is shown.
    pub code_id: String,
    /// The block exactly as written.
    pub full_text: String,
}

impl LogicBlock {
    /// Parses `<Logic …props>source</Logic>` and registers the source with the document's runtime.
    pub fn parse(input: &mut ConundrumInput) -> ConundrumModalResult<LogicBlock> {
        let start = input.input.checkpoint();
        let result = Self::parse_inner(input);
        if result.is_err() {
            input.input.reset(&start);
        }
        result
    }

    fn parse_inner(input: &mut ConundrumInput) -> ConundrumModalResult<LogicBlock> {
        let before = input.input;
        literal("<Logic").parse_next(input)?;
        // The tag name has to end here (`<Logical>` would be something else).
        peek(one_of([' ', '\t', '\n', '\r', '>'])).parse_next(input)?;
        let props = jsx_properties_string.parse_next(input)?.unwrap_or_default();
        '>'.parse_next(input)?;
        let raw: &str = take_until(0.., "</Logic>").parse_next(input)?;
        literal("</Logic>").parse_next(input)?;
        let consumed = before.len() - input.input.len();
        let full_text = before[..consumed].to_string();

        let code = dedent(raw);
        let inline = props.get_boolean("inline", None).map(|b| b.0).unwrap_or(false);
        let (render, mut prop_error) = read_render_mode(&props);
        if inline && !matches!(render, LogicRenderMode::Last | LogicRenderMode::Code) {
            prop_error = Some("An inline `<Logic>` block can only use render=\"last\" or render=\"code\".".to_string());
        }

        let (runtime, code_id) = {
            let mut state = input.state.write();
            (state.logic.clone(), state.dom.new_id().value())
        };
        runtime.register_source(&code);

        Ok(LogicBlock { code,
                        render,
                        inline,
                        prop_error,
                        code_id,
                        full_text })
    }

    pub fn is_block_level(&self) -> bool {
        !self.inline
    }

    fn runtime(res: &ArcState) -> LogicRuntime {
        res.read_arc().logic.clone()
    }

    fn outcome(&self, res: &ArcState) -> Option<LogicOutcome> {
        match self.render {
            LogicRenderMode::Code => None,
            _ => Some(Self::runtime(res).evaluate(&self.code)),
        }
    }

    fn code_block(&self) -> GeneralCodeBlock {
        GeneralCodeBlock { language: SupportedCodeBlockSyntax::Rust,
                           meta_data: None,
                           depth: 3,
                           content: self.code.clone(),
                           full_match: self.full_text.clone(),
                           id: DOMId::new(self.code_id.clone()) }
    }

    // MARK: HTML

    pub fn to_html(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(self.html_error(problem));
        }
        if self.inline {
            return Ok(self.inline_html(&res));
        }
        let mut html = String::from(r#"<div class="cdrm-logic not-prose my-4 w-full">"#);
        if matches!(self.render, LogicRenderMode::Code | LogicRenderMode::Both) {
            html += &self.code_block().to_html_js_component(Arc::clone(&res))?;
        }
        if let Some(outcome) = self.outcome(&res) {
            html += &Self::outcome_html(&outcome, self.render);
        }
        html += "</div>";
        Ok(html)
    }

    fn inline_html(&self, res: &ArcState) -> String {
        if self.render == LogicRenderMode::Code {
            return format!(r#"<code class="cdrm-logic-inline-code">{}</code>"#, escape_html(&self.code));
        }
        let outcome = Self::runtime(res).evaluate(&self.code);
        match (&outcome.error, &outcome.value) {
            (Some(e), _) => self.html_error(e),
            (None, Some(v)) => format!(r#"<span class="cdrm-logic-inline font-mono">{}</span>"#, escape_html(v)),
            (None, None) => String::new(),
        }
    }

    fn outcome_html(outcome: &LogicOutcome, mode: LogicRenderMode) -> String {
        let mut lines: Vec<String> = Vec::new();
        if mode == LogicRenderMode::All {
            lines.extend(outcome.printed.iter().cloned());
        }
        if let Some(value) = &outcome.value {
            lines.push(value.clone());
        }
        let mut html = String::new();
        if !lines.is_empty() {
            html += r#"<div class="cdrm-logic-output font-mono text-sm rounded-md border bg-muted px-4 py-3 mt-2 whitespace-pre-wrap">"#;
            html += &lines.iter()
                          .map(|line| format!(r#"<div class="cdrm-logic-output-line">{}</div>"#, escape_html(line)))
                          .collect::<String>();
            html += "</div>";
        }
        if let Some(error) = &outcome.error {
            html += &format!(
                r#"<div class="cdrm-logic-error font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 mt-2 whitespace-pre-wrap">{}</div>"#,
                escape_html(error)
            );
        }
        html
    }

    fn html_error(&self, message: &str) -> String {
        if self.inline {
            format!(r#"<span class="cdrm-logic-error text-destructive">⚠ {}</span>"#, escape_html(message))
        } else {
            format!(
                r#"<div class="cdrm-logic-error not-prose font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 my-4 whitespace-pre-wrap">{}</div>"#,
                escape_html(message)
            )
        }
    }

    // MARK: Text targets

    /// Markdown. For AI input, the source is always included with its output, since a model
    /// learns more from both.
    pub fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(format!("(Logic error: {})", problem));
        }
        let for_ai = res.read_arc().contains_modifier(&ConundrumModifier::ForAIInput);
        let show_code = for_ai || matches!(self.render, LogicRenderMode::Code | LogicRenderMode::Both);
        if self.inline {
            if self.render == LogicRenderMode::Code {
                return Ok(format!("`{}`", self.code));
            }
            return Ok(Self::text_output(&Self::runtime(&res).evaluate(&self.code), LogicRenderMode::Last));
        }
        let mut parts: Vec<String> = Vec::new();
        if show_code {
            parts.push(format!("```rhai\n{}\n```", self.code));
        }
        let mode = if for_ai && self.render == LogicRenderMode::Code { LogicRenderMode::Last } else { self.render };
        if mode != LogicRenderMode::Code {
            let output = Self::text_output(&Self::runtime(&res).evaluate(&self.code), mode);
            if !output.is_empty() {
                parts.push(if for_ai { format!("Output:\n```\n{}\n```", output) } else { output });
            }
        }
        Ok(format!("\n{}\n", parts.join("\n\n")))
    }

    pub fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(format!("(Logic error: {})", problem));
        }
        if self.render == LogicRenderMode::Code {
            return Ok(self.code.clone());
        }
        let output = Self::text_output(&Self::runtime(&res).evaluate(&self.code), self.render);
        Ok(if self.inline { output } else { format!("\n{}\n", output) })
    }

    fn text_output(outcome: &LogicOutcome, mode: LogicRenderMode) -> String {
        let mut lines: Vec<String> = Vec::new();
        if mode == LogicRenderMode::All {
            lines.extend(outcome.printed.iter().cloned());
        }
        if let Some(value) = &outcome.value {
            lines.push(value.clone());
        }
        if let Some(error) = &outcome.error {
            lines.push(format!("Error: {}", error));
        }
        lines.join("\n")
    }
}

fn read_render_mode(props: &ConundrumObject) -> (LogicRenderMode, Option<String>) {
    match props.get_string("render", None) {
        Ok(s) => match LogicRenderMode::from_str(&s.0) {
            Ok(mode) => (mode, None),
            Err(e) => (LogicRenderMode::Last, Some(e)),
        },
        // No `render` prop (or not a string): the default.
        Err(_) => (LogicRenderMode::Last, None),
    }
}

/// Removes blank leading/trailing lines and the indentation every line shares.
pub fn dedent(raw: &str) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let first = lines.iter().position(|l| !l.trim().is_empty());
    let last = lines.iter().rposition(|l| !l.trim().is_empty());
    let (Some(first), Some(last)) = (first, last) else {
        return String::new();
    };
    let body = &lines[first..=last];
    let indent = body.iter()
                     .filter(|l| !l.trim().is_empty())
                     .map(|l| l.len() - l.trim_start().len())
                     .min()
                     .unwrap_or(0);
    body.iter()
        .map(|l| if l.len() >= indent { &l[indent..] } else { l.trim_start() })
        .collect::<Vec<&str>>()
        .join("\n")
}

/// Escapes text for HTML content and attributes.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

#[allow(dead_code)]
fn internal_error(message: &str) -> ErrMode<ConundrumErrorVariant> {
    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_message(message)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    #[test]
    fn parses_a_block_with_props() {
        let mut input = wrap_test_conundrum_content("<Logic render=\"all\">\n    print(1);\n    2\n</Logic>");
        let block = LogicBlock::parse(&mut input).expect("Parses the block");
        assert_eq!(block.render, LogicRenderMode::All);
        assert_eq!(block.code, "print(1);\n2");
        assert!(!block.inline);
        assert!(input.input.is_empty());
    }

    #[test]
    fn rejects_all_outputs_inline() {
        let mut input = wrap_test_conundrum_content("<Logic inline render=\"all\">1</Logic>");
        let block = LogicBlock::parse(&mut input).expect("Parses the block");
        assert!(block.prop_error.is_some());
    }

    #[test]
    fn does_not_match_other_tags() {
        let mut input = wrap_test_conundrum_content("<Logical>1</Logical>");
        assert!(LogicBlock::parse(&mut input).is_err());
        assert_eq!(input.input, "<Logical>1</Logical>");
    }

    #[test]
    fn dedents() {
        assert_eq!(dedent("\n   a\n     b\n\n"), "a\n  b");
    }
}
