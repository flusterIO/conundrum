use std::{str::FromStr, sync::Arc};

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{components::{component_trait::ConundrumComponent, layout::table::table_component::TableComponent}, ui_types::children::Children},
        runtime::{
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::ConundrumModalResult,
                parse_state::{ConundrumModifier, ParseState},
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
        html::dom::dom_id::DOMId,
    },
    parsers::{
        conundrum::{
            logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
            rhai::{
                logic_cell::CellHandle,
                logic_runtime::{LogicOutcome, LogicRuntime},
                rhai_value_format::escape_html,
            },
        },
        markdown::code_block::{code_block_model::GeneralCodeBlock, supported_languages::SupportedCodeBlockSyntax},
    },
};

/// What a `<Logic>` block shows.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogicRenderMode {
    /// The block's final value. The default.
    #[default]
    Last,
    /// Everything printed, then the final value.
    All,
    /// The code, without its output. It still runs, since later blocks may use its variables,
    /// unless the block is private.
    Code,
    /// The code, then the final value.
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

/// ## Logic
///
/// Runs [Rhai](https://rhai.rs) code in a note and shows what it produced, like a notebook cell.
/// Blocks run in order and share their variables, and every `fn` defined in any block is available
/// to every other block and to the plot components' functions in the note (see [`LogicRuntime`]).
///
/// The full user-facing documentation lives in `embedded/component_docs/logic-full.mdx` and is
/// registered through [`logic_component_config`](super::logic_config::logic_component_config).
///
/// ### Properties
///
/// - `render` (optional): `"last"` (default), `"all"`, `"code"` or `"both"`. See
///   [`LogicRenderMode`].
/// - `inline` (optional): renders inside the surrounding text. Only `"last"` and `"code"`.
/// - `private` (optional): shares no variables or functions with the rest of the note.
///
/// Its children are the Rhai code, taken as written rather than parsed as Conundrum (see
/// [`EmbeddableComponentId::takes_raw_children`](crate::output::general::component_constants::component_ids::EmbeddableComponentId::takes_raw_children)).
///
/// ### Example
///
/// ```tsx
/// <Logic render="both">
/// fn square(x) { x * x }
/// square(4)
/// </Logic>
/// ```
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogicComponent {
    /// The Rhai code, with common indentation removed.
    pub code: String,
    pub render: LogicRenderMode,
    pub inline: bool,
    /// Shares no variables or functions with the rest of the note, in either direction.
    pub private: bool,
    /// A problem with the properties, shown instead of the block.
    pub prop_error: Option<String>,
    /// DOM id for the code block, when the code is shown.
    pub code_id: String,
    /// The block's place in the note. `None` when the component didn't come from parsing a note
    /// (it was deserialized), in which case it runs on its own.
    #[serde(skip)]
    #[typeshare(skip)]
    pub cell: Option<CellHandle>,
}

impl LogicComponent {
    pub fn is_block_level(&self) -> bool {
        !self.inline
    }

    fn runtime(res: &ArcState) -> LogicRuntime {
        res.read_arc().logic.clone()
    }

    pub(crate) fn outcome(&self, res: &ArcState) -> Option<LogicOutcome> {
        match self.render {
            LogicRenderMode::Code => None,
            _ => Some(self.evaluate(res)),
        }
    }

    /// Runs the block, reporting an error to the note's warnings so the app can list it.
    fn evaluate(&self, res: &ArcState) -> LogicOutcome {
        let runtime = Self::runtime(res);
        let outcome = match &self.cell {
            Some(cell) => runtime.evaluate(cell),
            None => runtime.evaluate(&runtime.register_cell(&self.code, true)),
        };
        if let Some(error) = &outcome.error {
            self.report(res, error);
        }
        outcome
    }

    /// Adds a problem with this block to the note's warnings. The message names the block by its
    /// first line of code, since a note can have many.
    fn report(&self, res: &ArcState, problem: &str) {
        let first_line = self.code.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
        let excerpt: String = if first_line.chars().count() > 48 {
            format!("{}…", first_line.chars().take(47).collect::<String>())
        } else {
            first_line.to_string()
        };
        let msg = if excerpt.is_empty() { String::from("Logic block") } else { format!("Logic block `{}`", excerpt) };
        let mut warning = ConundrumError::from_msg_and_details(&msg, problem);
        warning.purpose = Some(ConundrumErrorPurpose::SyntaxError);
        ParseState::report_warning(res, warning);
    }

    fn code_block(&self) -> GeneralCodeBlock {
        GeneralCodeBlock { language: SupportedCodeBlockSyntax::Rust,
                           meta_data: None,
                           depth: 3,
                           content: self.code.clone(),
                           full_match: self.code.clone(),
                           id: DOMId::new(self.code_id.clone()) }
    }

    fn inline_html(&self, res: &ArcState) -> String {
        if self.render == LogicRenderMode::Code {
            return format!(r#"<code class="cdrm-logic-inline-code">{}</code>"#, escape_html(&self.code));
        }
        let outcome = self.evaluate(res);
        // `cdrm(…)`: rendered in place by Conundrum.
        if let (None, Some(source)) = (&outcome.error, &outcome.value_conundrum) {
            return match Children::inline_from_with_state(source.trim(), Arc::clone(res))
                .and_then(|children| children.render(Arc::clone(res)))
            {
                Ok(html) => format!(r#"<span class="cdrm-logic-rendered">{}</span>"#, html),
                Err(e) => self.html_error(&format!("Couldn't render the cdrm(…) output: {:?}", e)),
            };
        }
        if let (None, Some(code), Some(_)) = (&outcome.error, &outcome.value, &outcome.value_code) {
            return format!(r#"<code class="cdrm-logic-inline-code">{}</code>"#, escape_html(code));
        }
        match (&outcome.error, &outcome.value) {
            (Some(e), _) => self.html_error(e),
            (None, Some(v)) => match outcome.value_latex.as_deref().and_then(|l| math_html(l, false, res)) {
                Some(math) => format!(r#"<span class="cdrm-math cdrm-math-inline">{}</span>"#, math),
                None => format!(r#"<span class="cdrm-logic-inline font-mono">{}</span>"#, escape_html(v)),
            },
            (None, None) => String::new(),
        }
    }

    /// Generated code, like `f.to_numpy()`, as a code block like any other.
    fn generated_code_block(&self, code: &str, language: &str) -> GeneralCodeBlock {
        GeneralCodeBlock { language: if language == "python" {
                               SupportedCodeBlockSyntax::Python
                           } else {
                               SupportedCodeBlockSyntax::Rust
                           },
                           meta_data: None,
                           depth: 3,
                           content: code.to_string(),
                           full_match: code.to_string(),
                           id: DOMId::new(format!("{}-result", self.code_id)) }
    }

    fn outcome_html(&self, outcome: &LogicOutcome, mode: LogicRenderMode, res: &ArcState) -> String {
        let mut lines: Vec<String> = Vec::new();
        if mode == LogicRenderMode::All {
            lines.extend(outcome.printed.iter().cloned());
        }
        // A symbolic result is shown as display math below any printed lines.
        let math = outcome.value_latex.as_deref().and_then(|l| math_html(l, true, res));
        // `cdrm(…)` is rendered by Conundrum as part of the note, not shown as text.
        let rendered = outcome.value_conundrum.as_deref().map(|source| {
            ConundrumString(source.to_string()).to_children(Arc::clone(res))
                                                .and_then(|children| children.render(Arc::clone(res)))
                                                .map_err(|e| format!("Couldn't render the cdrm(…) output: {:?}", e))
        });
        let table = outcome.value_table.as_ref().map(|csv| {
                                                      let left = outcome.value.as_deref().and_then(rows_left);
                                                      (TableComponent { csv: csv.clone(),
                                                                        no_filter: true,
                                                                        ..Default::default() }.to_html_js_component(Arc::clone(res)), left)
                                                  });
        let code = match (&outcome.value, &outcome.value_code) {
            (Some(code), Some(language)) => {
                Some(self.generated_code_block(code, language).to_html_js_component(Arc::clone(res)))
            }
            _ => None,
        };
        if let (Some(value), None, None, None, None) = (&outcome.value, &math, &rendered, &table, &code) {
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
        if let Some(math) = math {
            html += &format!(r#"<div class="cdrm-logic-math cdrm-math cdrm-math-block mt-2 overflow-x-auto">{}</div>"#, math);
        }
        match code {
            Some(Ok(code)) => html += &format!(r#"<div class="cdrm-logic-code mt-2">{}</div>"#, code),
            Some(Err(problem)) => html += &self.html_error(&format!("Couldn't show the code: {:?}", problem)),
            None => {}
        }
        if let Some((Ok(table), left)) = table {
            let left = left.map(|left| format!(r#"<div class="text-sm text-muted-foreground mt-1">{}</div>"#, escape_html(left)));
            html += &format!(r#"<div class="cdrm-logic-table mt-2">{}{}</div>"#, table, left.unwrap_or_default());
        }
        match rendered {
            Some(Ok(content)) => html += &format!(r#"<div class="cdrm-logic-rendered mt-2">{}</div>"#, content),
            Some(Err(problem)) => {
                html += &format!(
                    r#"<div class="cdrm-logic-error font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 mt-2 whitespace-pre-wrap overflow-x-auto">{}</div>"#,
                    escape_html(&problem)
                )
            }
            None => {}
        }
        if let Some(error) = &outcome.error {
            html += &format!(
                r#"<div class="cdrm-logic-error font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 mt-2 whitespace-pre-wrap overflow-x-auto">{}</div>"#,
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
                r#"<div class="cdrm-logic-error not-prose font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 my-4 whitespace-pre-wrap overflow-x-auto">{}</div>"#,
                escape_html(message)
            )
        }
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

impl HtmlJsComponentResult for LogicComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            self.report(&res, problem);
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
            html += &self.outcome_html(&outcome, self.render, &res);
        }
        html += "</div>";
        Ok(html)
    }
}

impl MarkdownComponentResult for LogicComponent {
    /// For AI input, the code is always included with its output, since a model learns more from
    /// both.
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(format!("(Logic error: {})", problem));
        }
        let for_ai = res.read_arc().contains_modifier(&ConundrumModifier::ForAIInput);
        let show_code = for_ai || matches!(self.render, LogicRenderMode::Code | LogicRenderMode::Both);
        if self.inline {
            if self.render == LogicRenderMode::Code {
                return Ok(format!("`{}`", self.code));
            }
            let outcome = self.evaluate(&res);
            if let (Some(latex), false, None) = (&outcome.value_latex, for_ai, &outcome.error) {
                return Ok(format!("${}$", latex));
            }
            if let (Some(source), false, None) = (&outcome.value_conundrum, for_ai, &outcome.error) {
                return Ok(source.trim().to_string());
            }
            if let (Some(_), Some(code), false, None) = (&outcome.value_code, &outcome.value, for_ai, &outcome.error) {
                return Ok(if code.contains('\n') { code.clone() } else { format!("`{}`", code) });
            }
            return Ok(Self::text_output(&outcome, LogicRenderMode::Last));
        }
        let mut parts: Vec<String> = Vec::new();
        if show_code {
            parts.push(format!("```rhai\n{}\n```", self.code));
        }
        // A private block that only shows its code is an example, and never runs.
        let mode = if for_ai && self.render == LogicRenderMode::Code && !self.private { LogicRenderMode::Last } else { self.render };
        if mode != LogicRenderMode::Code {
            let mut outcome = self.evaluate(&res);
            // Outside AI input, a symbolic result is written as display math after the text.
            let math = match (&outcome.value_latex, for_ai) {
                (Some(latex), false) => outcome.value.take().map(|_| format!("$$\n{}\n$$", latex)),
                _ => None,
            };
            // `cdrm(…)` is written into the document as it is.
            let rendered = match (&outcome.value_conundrum, for_ai) {
                (Some(source), false) => outcome.value.take().map(|_| source.trim().to_string()),
                _ => None,
            };
            let code = match (&outcome.value_code, for_ai) {
                (Some(language), false) => outcome.value.take().map(|code| format!("```{}\n{}\n```", language, code)),
                _ => None,
            };
            let output = Self::text_output(&outcome, mode);
            if !output.is_empty() {
                parts.push(if for_ai { format!("Output:\n```\n{}\n```", output) } else { output });
            }
            parts.extend(math);
            parts.extend(code);
            parts.extend(rendered);
        }
        Ok(format!("\n{}\n", parts.join("\n\n")))
    }
}

impl PlainTextComponentResult for LogicComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(format!("(Logic error: {})", problem));
        }
        if self.render == LogicRenderMode::Code {
            return Ok(self.code.clone());
        }
        let output = Self::text_output(&self.evaluate(&res), self.render);
        Ok(if self.inline { output } else { format!("\n{}\n", output) })
    }
}

impl ConundrumComponentResult for LogicComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_html_js_component(res)
    }
}

impl ConundrumComponent for LogicComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Logic)
    }

    /// `children` is the code as one `Text` element, since `Logic` takes raw children.
    fn from_props(props: ConundrumObject,
                  children: Option<Vec<ParsedElement>>,
                  state: ArcState)
                  -> ConundrumModalResult<Self>
        where Self: Sized {
        let raw = match children.as_deref() {
            Some([ParsedElement::Text(t)]) => t.clone(),
            _ => String::new(),
        };
        let code = dedent(&raw);
        let flag = |key: &str| props.get_boolean(key, None).map(|b| b.0).unwrap_or(false);
        let inline = flag("inline");
        let private = flag("private");
        let (render, mut prop_error) = read_render_mode(&props);
        if inline && !matches!(render, LogicRenderMode::Last | LogicRenderMode::Code) {
            prop_error = Some("An inline `<Logic>` block can only use render=\"last\" or render=\"code\".".to_string());
        }
        let (runtime, code_id) = {
            let mut s = state.write();
            (s.logic.clone(), s.dom.new_id().value())
        };
        let cell = Some(runtime.register_cell(&code, private));
        Ok(LogicComponent { code,
                            render,
                            inline,
                            private,
                            prop_error,
                            code_id,
                            cell })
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

/// The line under a long table that says how many rows it doesn't show.
fn rows_left(shown: &str) -> Option<&str> {
    shown.lines().last().filter(|line| line.starts_with("… ") && line.ends_with(" more rows"))
}

/// KaTeX HTML for a symbolic result's LaTeX, or `None` (show it as text) if KaTeX rejects it.
fn math_html(latex: &str, display: bool, res: &ArcState) -> Option<String> {
    let trusted = res.read_arc().trusted;
    ConundrumString(latex.to_string()).to_math(display, trusted).ok()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        lang::runtime::parse_conundrum_string::parse_elements, testing::wrap_test_content::wrap_test_conundrum_content,
    };

    fn render(content: &str) -> String {
        let mut input = wrap_test_conundrum_content(content);
        let elements = parse_elements(&mut input).unwrap_or_else(|e| panic!("Parses {:?}: {:?}", content, e));
        elements.iter()
                .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                .collect()
    }

    #[test]
    fn cdrm_output_is_rendered_by_conundrum() {
        let html = render("<Logic>\nlet x = sym(\"x\");\nlet f = x ** 2;\ncdrm(`$$\nf(x) = ${f.latex()}\n$$`)\n</Logic>\n");
        assert!(html.contains("cdrm-logic-rendered") && html.contains("katex"), "{}", html);
        assert!(!html.contains("$$") && !html.contains("${"), "Not shown as source: {}", html);
    }

    #[test]
    fn cdrm_text_is_parsed_as_conundrum() {
        let html = render("<Logic>\nlet n = 3;\ncdrm(`There are **${n}** cases.`)\n</Logic>\n");
        assert!(html.contains("font-bold\">3<"), "{}", html);
    }

    #[test]
    fn code_is_not_parsed_as_markdown() {
        let html = render("<Logic>\nlet a = [2, 3];\n// *not* emphasis\na[0] * a[1] * 7\n</Logic>\n");
        assert!(html.contains(">42<"), "Runs the code as written: {}", html);
    }

    #[test]
    fn functions_reach_other_blocks_and_plots() {
        let html = render("<Logic render=\"code\">\nfn cube(x) { x * x * x }\n</Logic>\n\n<Logic>\ncube(3)\n</Logic>\n\n<Plot fn={(x) => cube(x)} xMin={-2} xMax={2} />\n");
        assert!(html.contains(">27<"), "The second block shows cube(3): {}", html);
        assert!(html.contains("data-cdrm-plot") && html.contains("-8.0"), "The plot calls cube: {}", html);
    }

    #[test]
    fn inline_blocks_work_mid_sentence() {
        for content in ["Number <Logic inline>\n1 + 1\n</Logic>\n",
                        "Number <Logic inline>1 + 1</Logic> and more\n",
                        "<Logic inline>\n1 + 1\n</Logic>\n"]
        {
            let html = render(content);
            assert!(html.contains("cdrm-logic-inline") && html.contains(">2<"),
                    "{:?} renders its value inline: {}",
                    content,
                    html);
        }
    }

    #[test]
    fn shows_printed_lines_with_render_all() {
        let html = render("<Logic render=\"all\">\n    print(1);\n    2\n</Logic>\n");
        assert!(html.contains(">1<") && html.contains(">2<"), "{}", html);
    }

    #[test]
    fn rejects_all_outputs_inline() {
        let html = render("Text <Logic inline render=\"all\">1</Logic>\n");
        assert!(html.contains("cdrm-logic-error"), "{}", html);
    }

    #[test]
    fn symbolic_results_render_as_math() {
        let html = render("<Logic>\nexpr(\"x^3\").diff(\"x\")\n</Logic>\n");
        assert!(html.contains("cdrm-logic-math") && html.contains("katex"), "{}", html);
        let html = render("The derivative is <Logic inline>expr(\"x^3\").diff(\"x\")</Logic>.\n");
        assert!(html.contains("cdrm-math-inline") && html.contains("katex"), "{}", html);
    }

    #[test]
    fn symbolic_errors_are_descriptive() {
        let html = render("<Logic>\nexpr(\"(x + 1\")\n</Logic>\n");
        assert!(html.contains("cdrm-logic-error") && html.contains("parentheses don&#39;t match"), "{}", html);
    }

    #[test]
    fn errors_are_reported_as_warnings() {
        let mut input = wrap_test_conundrum_content("<Logic>\nlet a = 1;\nundefined_fn(a)\n</Logic>\n");
        let elements = parse_elements(&mut input).expect("Parses");
        for e in &elements {
            e.to_html_js_component(Arc::clone(&input.state)).expect("Renders");
            e.to_html_js_component(Arc::clone(&input.state)).expect("Renders twice");
        }
        let warnings = input.state.read_arc().data.warnings.clone();
        assert_eq!(warnings.len(), 1, "Reported once: {:?}", warnings);
        assert_eq!(warnings[0].msg, "Logic block `let a = 1;`");
        assert!(warnings[0].details.as_deref().unwrap_or("").contains("undefined_fn"), "{:?}", warnings);
    }

    #[test]
    fn dedents() {
        assert_eq!(dedent("\n   a\n     b\n\n"), "a\n  b");
    }
}
