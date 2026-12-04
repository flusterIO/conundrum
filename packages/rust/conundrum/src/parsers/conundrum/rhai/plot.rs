//! `<Plot />`: line plots of arrow functions, evaluated with the note's Rhai runtime.
//!
//! ```conundrum
//! <Plot fn={(x) => sin(x)} fn2={(x) => cos(x)} label="sin" label2="cos" xMin={-6.28} xMax={6.28} />
//! <Plot xt={(t) => cos(3.0 * t)} yt={(t) => sin(2.0 * t)} title="Lissajous" />
//! ```

use serde::{Deserialize, Serialize};
use winnow::{
    Parser,
    combinator::peek,
    stream::Stream,
    token::{literal, one_of},
};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        runtime::{
            state::{conundrum_error_variant::ConundrumModalResult, parse_state::ConundrumModifier},
            traits::conundrum_input::{ArcState, ConundrumInput},
        },
    },
    parsers::{
        conundrum::{
            logic::{lambda::LogicLambda, object::object::ConundrumObject, token::ConundrumLogicToken},
            rhai::{
                logic_block::escape_html,
                logic_runtime::CompiledFunctions,
                plot_svg::{SvgPlotSpec, SvgSeries, axis_ranges, render_plot_svg},
                rhai_value_format::format_float,
            },
        },
        parser_components::consume_white_space::consume_white_space,
        react::parser_components::jsx_properties::any_jsx_property::jsx_properties_string,
    },
};

const DEFAULT_SAMPLES: u32 = 400;
const MAX_SAMPLES: u32 = 5_000;
const MAX_SERIES: usize = 9;

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlotSeries {
    pub lambda: LogicLambda,
    pub label: Option<String>,
}

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ParametricSeries {
    pub x: LogicLambda,
    pub y: LogicLambda,
    pub label: Option<String>,
}

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlotComponent {
    /// `fn`, `fn2` … `fn9`: y as a function of x.
    pub series: Vec<PlotSeries>,
    /// `xt` and `yt`: x and y as functions of t.
    pub parametric: Option<ParametricSeries>,
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: Option<f64>,
    pub y_max: Option<f64>,
    pub t_min: f64,
    pub t_max: f64,
    pub samples: u32,
    pub title: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub height: f64,
    pub grid: bool,
    pub id: String,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
    pub full_text: String,
}

impl PlotComponent {
    /// Parses `<Plot …props />`.
    pub fn parse(input: &mut ConundrumInput) -> ConundrumModalResult<PlotComponent> {
        let start = input.input.checkpoint();
        let result = Self::parse_inner(input);
        if result.is_err() {
            input.input.reset(&start);
        }
        result
    }

    fn parse_inner(input: &mut ConundrumInput) -> ConundrumModalResult<PlotComponent> {
        let before = input.input;
        literal("<Plot").parse_next(input)?;
        peek(one_of([' ', '\t', '\n', '\r', '/'])).parse_next(input)?;
        let props = jsx_properties_string.parse_next(input)?.unwrap_or_default();
        consume_white_space(0..).parse_next(input)?;
        literal("/>").parse_next(input)?;
        let consumed = before.len() - input.input.len();
        let full_text = before[..consumed].to_string();
        let id = input.state.write().dom.new_id().value();
        Ok(Self::from_props(&props, id, full_text))
    }

    fn from_props(props: &ConundrumObject, id: String, full_text: String) -> PlotComponent {
        let mut prop_error: Option<String> = None;
        let mut series = Vec::new();
        for index in 1..=MAX_SERIES {
            let key = if index == 1 { "fn".to_string() } else { format!("fn{}", index) };
            let label_key = if index == 1 { "label".to_string() } else { format!("label{}", index) };
            match get_lambda(props, &key) {
                Some(Ok(lambda)) => {
                    if lambda.params.len() != 1 {
                        prop_error = Some(format!("`{}` should take one parameter, like {{(x) => x ** 2}}.", key));
                    }
                    series.push(PlotSeries { lambda,
                                             label: get_string(props, &label_key) });
                }
                Some(Err(e)) => prop_error = Some(e),
                None => {}
            }
        }

        let parametric = match (get_lambda(props, "xt"), get_lambda(props, "yt")) {
            (Some(Ok(x)), Some(Ok(y))) => Some(ParametricSeries { x,
                                                                  y,
                                                                  label: get_string(props, "label") }),
            (None, None) => None,
            (Some(Err(e)), _) | (_, Some(Err(e))) => {
                prop_error = Some(e);
                None
            }
            _ => {
                prop_error = Some("A parametric plot needs both `xt` and `yt`.".to_string());
                None
            }
        };

        if series.is_empty() && parametric.is_none() && prop_error.is_none() {
            prop_error = Some("Give the plot a function, like fn={(x) => x ** 2}, or xt and yt for a parametric curve.".to_string());
        }

        let x_min = get_number(props, "xMin").unwrap_or(-10.0);
        let x_max = get_number(props, "xMax").unwrap_or(10.0);
        if x_max <= x_min && prop_error.is_none() {
            prop_error = Some("`xMax` must be greater than `xMin`.".to_string());
        }
        let t_min = get_number(props, "tMin").unwrap_or(0.0);
        let t_max = get_number(props, "tMax").unwrap_or(std::f64::consts::TAU);

        PlotComponent { series,
                        parametric,
                        x_min,
                        x_max,
                        y_min: get_number(props, "yMin"),
                        y_max: get_number(props, "yMax"),
                        t_min,
                        t_max,
                        samples: get_number(props, "samples").map(|n| n as u32)
                                                             .unwrap_or(DEFAULT_SAMPLES)
                                                             .clamp(2, MAX_SAMPLES),
                        title: get_string(props, "title"),
                        x_label: get_string(props, "xLabel"),
                        y_label: get_string(props, "yLabel"),
                        height: get_number(props, "height").unwrap_or(320.0),
                        grid: props.get_boolean("grid", None).map(|b| b.0).unwrap_or(true),
                        id,
                        prop_error,
                        full_text }
    }

    pub fn is_block_level(&self) -> bool {
        true
    }

    /// The Rhai functions for every series, named `__cdrm_plot_N`.
    fn rhai_functions(&self) -> String {
        let mut functions: Vec<String> =
            self.series.iter().enumerate().map(|(i, s)| s.lambda.to_rhai_fn(&format!("__cdrm_plot_{}", i))).collect();
        if let Some(p) = &self.parametric {
            functions.push(p.x.to_rhai_fn("__cdrm_plot_xt"));
            functions.push(p.y.to_rhai_fn("__cdrm_plot_yt"));
        }
        functions.join("\n")
    }

    fn compile(&self, res: &ArcState) -> Result<CompiledFunctions, String> {
        let runtime = res.read_arc().logic.clone();
        runtime.compile_with_library(&self.rhai_functions())
    }

    /// Sampled points for every series, or the first error if a series produced nothing.
    fn sample(&self, compiled: &CompiledFunctions) -> Result<Vec<SvgSeries>, String> {
        let n = self.samples.max(2);
        let mut out = Vec::new();
        for (i, s) in self.series.iter().enumerate() {
            let name = format!("__cdrm_plot_{}", i);
            let points: Vec<(f64, f64)> = (0..n).map(|k| {
                                                    let x = self.x_min + (self.x_max - self.x_min) * k as f64 / (n - 1) as f64;
                                                    (x, compiled.call_f64(&name, x))
                                                })
                                                .collect();
            if points.iter().all(|p| !p.1.is_finite()) {
                if let Err(e) = compiled.try_call_f64(&name, self.x_min) {
                    return Err(format!("{} failed: {}", s.lambda.source(), e));
                }
            }
            out.push(SvgSeries { label: s.label.clone(),
                                 points });
        }
        if let Some(p) = &self.parametric {
            let points: Vec<(f64, f64)> = (0..n).map(|k| {
                                                    let t = self.t_min + (self.t_max - self.t_min) * k as f64 / (n - 1) as f64;
                                                    (compiled.call_f64("__cdrm_plot_xt", t), compiled.call_f64("__cdrm_plot_yt", t))
                                                })
                                                .collect();
            if points.iter().all(|p| !p.0.is_finite() || !p.1.is_finite()) {
                for (name, lambda) in [("__cdrm_plot_xt", &p.x), ("__cdrm_plot_yt", &p.y)] {
                    if let Err(e) = compiled.try_call_f64(name, self.t_min) {
                        return Err(format!("{} failed: {}", lambda.source(), e));
                    }
                }
            }
            out.push(SvgSeries { label: p.label.clone(),
                                 points });
        }
        Ok(out)
    }

    // MARK: Rendering

    pub fn to_html(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(error_html(problem));
        }
        let compiled = match self.compile(&res) {
            Ok(c) => c,
            Err(e) => return Ok(error_html(&e)),
        };
        let series = match self.sample(&compiled) {
            Ok(s) => s,
            Err(e) => return Ok(error_html(&e)),
        };
        let spec = SvgPlotSpec { id: self.id.clone(),
                                 series,
                                 x_range: if self.series.is_empty() { None } else { Some((self.x_min, self.x_max)) },
                                 y_min: self.y_min,
                                 y_max: self.y_max,
                                 title: self.title.clone(),
                                 x_label: self.x_label.clone(),
                                 y_label: self.y_label.clone(),
                                 height: self.height,
                                 grid: self.grid };
        Ok(render_plot_svg(&spec))
    }

    /// A description, plus a small table of values for AI input.
    pub fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(format!("(Plot error: {})", problem));
        }
        let for_ai = res.read_arc().contains_modifier(&ConundrumModifier::ForAIInput);
        let mut text = self.description();
        if for_ai {
            if let Ok(compiled) = self.compile(&res) {
                for (i, s) in self.series.iter().enumerate() {
                    let name = format!("__cdrm_plot_{}", i);
                    text += &format!("\n\n| x | {} |\n| --- | --- |", s.label.clone().unwrap_or_else(|| s.lambda.source()));
                    for k in 0..9 {
                        let x = self.x_min + (self.x_max - self.x_min) * k as f64 / 8.0;
                        text += &format!("\n| {} | {} |", format_float(x), format_float(compiled.call_f64(&name, x)));
                    }
                }
            }
        }
        Ok(format!("\n{}\n", text))
    }

    pub fn to_plain_text(&self, _res: ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.prop_error {
            return Ok(format!("(Plot error: {})", problem));
        }
        Ok(format!("\n{}\n", self.description()))
    }

    /// The plot drawn with Braille characters, for the terminal.
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        use crate::output::text::{ansi, terminal_plot::render_braille_plot};
        let error = |message: &str| Ok(ansi::fg(ansi::AnsiColor::Red, &format!("Plot error: {}", message)));
        if let Some(problem) = &self.prop_error {
            return error(problem);
        }
        let compiled = match self.compile(&res) {
            Ok(c) => c,
            Err(e) => return error(&e),
        };
        let series = match self.sample(&compiled) {
            Ok(s) => s,
            Err(e) => return error(&e),
        };
        let finite: Vec<(f64, f64)> = series.iter()
                                            .flat_map(|s| s.points.iter().copied())
                                            .filter(|(x, y)| x.is_finite() && y.is_finite())
                                            .collect();
        if finite.is_empty() {
            return error("every value was undefined");
        }
        let x_range = if self.series.is_empty() { None } else { Some((self.x_min, self.x_max)) };
        let (x, y) = axis_ranges(&finite, x_range, self.y_min, self.y_max);
        let mut out = String::new();
        if let Some(title) = &self.title {
            out += &ansi::bold(title);
            out += "\n";
        }
        // Keep roughly the web plot's proportions: ~1 row per 20px of height.
        let rows = (self.height / 20.0).round().clamp(6.0, 30.0) as usize;
        out += &render_braille_plot(&series, x, y, 64, rows);
        if let Some(label) = &self.x_label {
            out += &format!("\n{}", ansi::dim(label));
        }
        Ok(out)
    }

    fn description(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for s in &self.series {
            let name = s.label.clone().map(|l| format!("{}: ", l)).unwrap_or_default();
            parts.push(format!("{}y = {}", name, s.lambda.source()));
        }
        if let Some(p) = &self.parametric {
            parts.push(format!("x(t) = {}, y(t) = {} for t from {} to {}",
                               p.x.source(),
                               p.y.source(),
                               format_float(self.t_min),
                               format_float(self.t_max)));
        }
        let range = if self.series.is_empty() {
            String::new()
        } else {
            format!(" for x from {} to {}", format_float(self.x_min), format_float(self.x_max))
        };
        let title = self.title.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        format!("[Plot: {}{}{}]", title, parts.join("; "), range)
    }
}

fn error_html(message: &str) -> String {
    format!(
        r#"<div class="cdrm-plot-error not-prose font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 my-4 whitespace-pre-wrap">{}</div>"#,
        escape_html(message)
    )
}

/// `Some(Ok)` for an arrow function, `Some(Err)` for a value that isn't one, `None` if absent.
fn get_lambda(props: &ConundrumObject, key: &str) -> Option<Result<LogicLambda, String>> {
    let entry = props.data.get(key)?;
    match entry.value() {
        ParsedElement::Logic(ConundrumLogicToken::Lambda(l)) => Some(Ok(l.clone())),
        _ => Some(Err(format!("`{}` should be an arrow function, like {}={{(x) => x ** 2}}.", key, key))),
    }
}

fn get_number(props: &ConundrumObject, key: &str) -> Option<f64> {
    if let Ok(n) = props.get_number(key, None) {
        return Some(n.as_float());
    }
    // Also accept quoted numbers, e.g. xMin="-2".
    props.get_string(key, None).ok().and_then(|s| s.0.trim().parse::<f64>().ok())
}

fn get_string(props: &ConundrumObject, key: &str) -> Option<String> {
    props.get_string(key, None).ok().map(|s| s.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    #[test]
    fn parses_a_function_plot() {
        let mut input = wrap_test_conundrum_content(r#"<Plot fn={(x) => x * x} xMin={-2} xMax={2} title="Parabola" />"#);
        let plot = PlotComponent::parse(&mut input).expect("Parses the plot");
        assert!(plot.prop_error.is_none(), "{:?}", plot.prop_error);
        assert_eq!(plot.series.len(), 1);
        assert_eq!(plot.x_min, -2.0);
        assert_eq!(plot.title.as_deref(), Some("Parabola"));
        let html = plot.to_html(std::sync::Arc::clone(&input.state)).expect("Renders");
        assert!(html.contains("<svg"));
    }

    #[test]
    fn reports_a_missing_function() {
        let mut input = wrap_test_conundrum_content(r#"<Plot title="Nothing" />"#);
        let plot = PlotComponent::parse(&mut input).expect("Parses the plot");
        assert!(plot.prop_error.is_some());
    }
}
