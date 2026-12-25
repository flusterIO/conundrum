use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::{
            error_bars::{ErrorInput, error_key},
            plot_data::{PlotContext, PlotInput, get_number, get_string, linspace},
        },
        runtime::traits::conundrum_input::ArcState,
    },
    parsers::conundrum::{logic::object::object::ConundrumObject, rhai::rhai_value_format::format_float},
};

/// The most series a plot takes: `y`, `y2` … `y9`.
pub const MAX_SERIES: usize = 9;
const DEFAULT_SAMPLES: u32 = 400;
const MAX_SAMPLES: u32 = 5_000;

#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct XySeriesInput {
    /// The property it came from (`y`, `fn2`, …).
    pub key: String,
    pub input: PlotInput,
    pub label: Option<String>,
    pub x_error: Option<ErrorInput>,
    pub y_error: Option<ErrorInput>,
}

impl XySeriesInput {
    /// Which series it is, from 1: the number at the end of its property, whichever come before it.
    fn number(&self) -> usize {
        let digits: String = self.key.chars().filter(char::is_ascii_digit).collect();
        digits.parse().unwrap_or(1)
    }
}

/// ## X/Y series
///
/// The data properties shared by line, scatter and bar plots:
///
/// - `y` (or `fn`), `y2` … `y9`: a function of x (`y={(x) => sin(x)}`), an array, or a column,
///   with legend labels `label`, `label2` … `label9`.
/// - `x`: an array or column of numbers or labels. Functions are sampled over it, or over
///   `xMin`..`xMax` (default -10..10) in `samples` steps (default 400) when it's not given.
///   Arrays without `x` are plotted against their index.
/// - `yError` and `xError` … `yError9` and `xError9`: error bars. See [`ErrorInput`].
/// - `xt` and `yt`: a parametric curve over `tMin`..`tMax` (default 0..2π).
///
/// `labels` and `values` are aliases of `x` and `y`, for charts that read better that way.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct XySeriesData {
    pub series: Vec<XySeriesInput>,
    pub x: Option<PlotInput>,
    pub xt: Option<PlotInput>,
    pub yt: Option<PlotInput>,
    pub x_min: f64,
    pub x_max: f64,
    pub t_min: f64,
    pub t_max: f64,
    pub samples: u32,
    pub dataset: Option<String>,
}

/// One resolved series: x values as numbers or category labels, and y values.
pub struct XySeries {
    pub label: Option<String>,
    pub x: XValues,
    pub y: Vec<f64>,
    /// Plotly's `error_x`.
    pub x_error: Option<Value>,
    /// Plotly's `error_y`.
    pub y_error: Option<Value>,
}

pub enum XValues {
    Numbers(Vec<f64>),
    Labels(Vec<String>),
}

impl XValues {
    pub fn to_json(&self) -> Value {
        match self {
            XValues::Numbers(n) => json!(n),
            XValues::Labels(l) => json!(l),
        }
    }
}

impl XySeries {
    /// Adds the error bars to a trace.
    pub fn add_errors(&self, trace: &mut Value) {
        for (key, error) in [("error_x", &self.x_error), ("error_y", &self.y_error)] {
            if let Some(error) = error {
                trace[key] = error.clone();
            }
        }
    }
}

impl XySeriesData {
    /// Reads the series properties. Returns the data and the first problem with it, if any.
    pub fn from_props(props: &ConundrumObject, dataset: Option<String>) -> (XySeriesData, Option<String>) {
        let mut problem: Option<String> = None;
        // Error bars without the series they belong to.
        let mut missing_series: Option<(char, usize)> = None;
        let mut take = |key: &str| -> Option<PlotInput> {
            match PlotInput::from_props(props, key)? {
                Ok(input) => Some(input),
                Err(e) => {
                    problem.get_or_insert(e);
                    None
                }
            }
        };
        let mut series = Vec::new();
        let mut error_problem: Option<String> = None;
        let mut errors = |axis: char, i: usize| {
            ErrorInput::from_props(props, axis, i).unwrap_or_else(|e| {
                                                      error_problem.get_or_insert(e);
                                                      None
                                                  })
        };
        for i in 1..=MAX_SERIES {
            let keys: Vec<String> = if i == 1 {
                vec!["y".into(), "fn".into(), "values".into()]
            } else {
                vec![format!("y{}", i), format!("fn{}", i), format!("values{}", i)]
            };
            let (x_error, y_error) = (errors('x', i), errors('y', i));
            if let Some((key, input)) = keys.iter().find_map(|k| take(k).map(|input| (k.clone(), input))) {
                let label_key = if i == 1 { "label".to_string() } else { format!("label{}", i) };
                series.push(XySeriesInput { key,
                                            input,
                                            label: get_string(props, &label_key),
                                            x_error,
                                            y_error });
            } else if x_error.is_some() || y_error.is_some() {
                missing_series.get_or_insert((if y_error.is_some() { 'y' } else { 'x' }, i));
            }
        }
        let x = take("x").or_else(|| take("labels"));
        let xt = take("xt");
        let yt = take("yt");
        if xt.is_some() != yt.is_some() {
            problem.get_or_insert("A parametric curve needs both `xt` and `yt`.".to_string());
        }
        if series.is_empty() && xt.is_none() && problem.is_none() {
            problem = Some("Give the plot data: a function like y={(x) => x ** 2}, an array like y={[1, 4, 9]}, or a column of its dataset.".to_string());
        }
        if let Some(e) = error_problem {
            problem.get_or_insert(e);
        }
        if let Some((axis, i)) = missing_series {
            let y = if i == 1 { "y".to_string() } else { format!("y{}", i) };
            problem.get_or_insert(format!("`{}` needs the values it belongs to: add `{}`.", error_key(axis, i, false), y));
        }
        let x_min = get_number(props, "xMin").unwrap_or(-10.0);
        let x_max = get_number(props, "xMax").unwrap_or(10.0);
        if x_max <= x_min {
            problem.get_or_insert("`xMax` must be greater than `xMin`.".to_string());
        }
        let data = XySeriesData { series,
                                  x,
                                  xt,
                                  yt,
                                  x_min,
                                  x_max,
                                  t_min: get_number(props, "tMin").unwrap_or(0.0),
                                  t_max: get_number(props, "tMax").unwrap_or(std::f64::consts::TAU),
                                  samples: get_number(props, "samples").map(|n| n.round().max(2.0) as u32)
                                                                       .unwrap_or(DEFAULT_SAMPLES)
                                                                       .clamp(2, MAX_SAMPLES),
                                  dataset };
        (data, problem)
    }

    pub fn data_key(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    fn inputs(&self) -> Vec<(&str, &PlotInput)> {
        let mut inputs: Vec<(&str, &PlotInput)> = self.series.iter().map(|s| (s.key.as_str(), &s.input)).collect();
        let errors = self.series.iter().flat_map(|s| [&s.x_error, &s.y_error]).flatten();
        inputs.extend(errors.flat_map(ErrorInput::inputs).map(|input| ("error", input)));
        for (key, input) in [("x", &self.x), ("xt", &self.xt), ("yt", &self.yt)] {
            if let Some(input) = input {
                inputs.push((key, input));
            }
        }
        inputs
    }

    /// The x values given with `x`: numbers when they all are, labels otherwise. Text in the note stays
    /// text, so `labels={["2022", "2023"]}` are labels. A column is always read as text, so it's numbers
    /// when every value reads as one.
    fn given_x(&self, ctx: &PlotContext) -> Result<Option<XValues>, String> {
        let Some(input) = &self.x else {
            return Ok(None);
        };
        if input.as_function().is_some() {
            return Err("`x` should be an array or a column. Write functions of x in `y`.".to_string());
        }
        if let PlotInput::Array(_) = input {
            return Ok(Some(XValues::Numbers(ctx.numbers("x", input, &[])?)));
        }
        let labels = ctx.labels("x", input)?;
        let is_numbers = match input {
            PlotInput::Numbers(_) => true,
            PlotInput::Text(_) => false,
            _ => labels.iter().all(|l| l.trim().parse::<f64>().is_ok()),
        };
        if is_numbers {
            Ok(Some(XValues::Numbers(ctx.numbers("x", input, &[])?)))
        } else {
            Ok(Some(XValues::Labels(labels)))
        }
    }

    /// Runs the functions and reads the data: one series per `y`, plus the parametric curve.
    pub fn resolve(&self, res: &ArcState) -> Result<Vec<XySeries>, String> {
        self.resolve_in(&self.context(res, None)?)
    }

    /// What the series are read from. `beside` is another property with a value for each point.
    pub fn context(&self, res: &ArcState, beside: Option<(&str, &PlotInput)>) -> Result<PlotContext, String> {
        let mut inputs = self.inputs();
        inputs.extend(beside);
        PlotContext::new(res, self.dataset.as_deref(), &inputs)
    }

    pub fn resolve_in(&self, ctx: &PlotContext) -> Result<Vec<XySeries>, String> {
        let given_x = self.given_x(ctx)?;
        let n = self.samples as usize;
        let mut out = Vec::new();
        for s in &self.series {
            let error = |axis: char, input: &Option<ErrorInput>, points: usize| {
                input.as_ref().map(|e| e.resolve(ctx, &error_key(axis, s.number(), false), points)).transpose()
            };
            let label = s.label.clone().or_else(|| match &s.input {
                                           PlotInput::Column(c) => Some(c.clone()),
                                           PlotInput::Function(f) if self.series.len() > 1 => Some(f.source()),
                                           _ => None,
                                       });
            if s.input.as_function().is_some() {
                let x = match &given_x {
                    Some(XValues::Numbers(x)) => x.clone(),
                    Some(XValues::Labels(_)) => {
                        return Err(format!("`{}` is a function of x, so `x` needs to hold numbers.", s.key));
                    }
                    None => linspace(self.x_min, self.x_max, n),
                };
                let y = ctx.numbers(&s.key, &s.input, &[("x", &x)])?;
                out.push(XySeries { label,
                                    x: XValues::Numbers(x),
                                    x_error: error('x', &s.x_error, y.len())?,
                                    y_error: error('y', &s.y_error, y.len())?,
                                    y });
            } else {
                let y = ctx.numbers(&s.key, &s.input, &[])?;
                let x = match &given_x {
                    Some(XValues::Numbers(x)) => XValues::Numbers(x.clone()),
                    Some(XValues::Labels(l)) => XValues::Labels(l.clone()),
                    None => XValues::Numbers(ctx.places(&s.input, y.len())),
                };
                out.push(XySeries { label,
                                    x,
                                    x_error: error('x', &s.x_error, y.len())?,
                                    y_error: error('y', &s.y_error, y.len())?,
                                    y });
            }
        }
        if let (Some(xt), Some(yt)) = (&self.xt, &self.yt) {
            let t = linspace(self.t_min, self.t_max, n);
            let x = ctx.numbers("xt", xt, &[("t", &t)])?;
            let y = ctx.numbers("yt", yt, &[("t", &t)])?;
            out.push(XySeries { label: get_parametric_label(xt, yt, self.series.is_empty()),
                                x: XValues::Numbers(x),
                                y,
                                x_error: None,
                                y_error: None });
        }
        Ok(out)
    }

    /// What's plotted, for text output.
    pub fn describe(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for s in &self.series {
            let name = s.label.clone().map(|l| format!("{}: ", l)).unwrap_or_default();
            match &s.input {
                PlotInput::Function(f) => parts.push(format!("{}y = {}", name, f.source())),
                other => parts.push(format!("{}{}", name, other.describe())),
            }
        }
        if let (Some(xt), Some(yt)) = (&self.xt, &self.yt) {
            parts.push(format!("x(t) = {}, y(t) = {} for t from {} to {}",
                               xt.describe(),
                               yt.describe(),
                               format_float(self.t_min),
                               format_float(self.t_max)));
        }
        let functions = self.series.iter().any(|s| s.input.as_function().is_some());
        let range = if functions && self.x.is_none() {
            format!(" for x from {} to {}", format_float(self.x_min), format_float(self.x_max))
        } else {
            String::new()
        };
        let dataset = self.dataset.as_ref().map(|d| format!(" from dataset `{}`", d)).unwrap_or_default();
        format!("{}{}{}", parts.join("; "), range, dataset)
    }
}

fn get_parametric_label(_xt: &PlotInput, _yt: &PlotInput, only: bool) -> Option<String> {
    if only { None } else { Some("parametric".to_string()) }
}
