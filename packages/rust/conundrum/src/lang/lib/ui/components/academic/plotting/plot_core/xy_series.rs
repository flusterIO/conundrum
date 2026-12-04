use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::plot_data::{
            PlotContext, PlotInput, get_number, get_string, linspace,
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

impl XySeriesData {
    /// Reads the series properties. Returns the data and the first problem with it, if any.
    pub fn from_props(props: &ConundrumObject, dataset: Option<String>) -> (XySeriesData, Option<String>) {
        let mut problem: Option<String> = None;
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
        for i in 1..=MAX_SERIES {
            let keys: Vec<String> = if i == 1 {
                vec!["y".into(), "fn".into(), "values".into()]
            } else {
                vec![format!("y{}", i), format!("fn{}", i), format!("values{}", i)]
            };
            if let Some((key, input)) = keys.iter().find_map(|k| take(k).map(|input| (k.clone(), input))) {
                let label_key = if i == 1 { "label".to_string() } else { format!("label{}", i) };
                series.push(XySeriesInput { key,
                                            input,
                                            label: get_string(props, &label_key) });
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
        for (key, input) in [("x", &self.x), ("xt", &self.xt), ("yt", &self.yt)] {
            if let Some(input) = input {
                inputs.push((key, input));
            }
        }
        inputs
    }

    /// The x values given with `x`: numbers when they all are, labels otherwise.
    fn given_x(&self, ctx: &PlotContext) -> Result<Option<XValues>, String> {
        let Some(input) = &self.x else {
            return Ok(None);
        };
        if input.as_function().is_some() {
            return Err("`x` should be an array or a column. Write functions of x in `y`.".to_string());
        }
        let labels = ctx.labels("x", input)?;
        if matches!(input, PlotInput::Numbers(_)) || labels.iter().all(|l| l.trim().parse::<f64>().is_ok()) {
            Ok(Some(XValues::Numbers(ctx.numbers("x", input, &[])?)))
        } else {
            Ok(Some(XValues::Labels(labels)))
        }
    }

    /// Runs the functions and reads the data: one series per `y`, plus the parametric curve.
    pub fn resolve(&self, res: &ArcState) -> Result<Vec<XySeries>, String> {
        let ctx = PlotContext::new(res, self.dataset.as_deref(), &self.inputs())?;
        let given_x = self.given_x(&ctx)?;
        let n = self.samples as usize;
        let mut out = Vec::new();
        for s in &self.series {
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
                                    y });
            } else {
                let y = ctx.numbers(&s.key, &s.input, &[])?;
                let x = match &given_x {
                    Some(XValues::Numbers(x)) => XValues::Numbers(x.clone()),
                    Some(XValues::Labels(l)) => XValues::Labels(l.clone()),
                    None => XValues::Numbers((0..y.len()).map(|i| i as f64).collect()),
                };
                out.push(XySeries { label, x, y });
            }
        }
        if let (Some(xt), Some(yt)) = (&self.xt, &self.yt) {
            let t = linspace(self.t_min, self.t_max, n);
            let x = ctx.numbers("xt", xt, &[("t", &t)])?;
            let y = ctx.numbers("yt", yt, &[("t", &t)])?;
            out.push(XySeries { label: get_parametric_label(xt, yt, self.series.is_empty()),
                                x: XValues::Numbers(x),
                                y });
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
