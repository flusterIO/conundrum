use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::{
            error_bars::{ErrorInput, error_key},
            plot_data::{PlotContext, PlotInput, get_number, linspace},
        },
        runtime::traits::conundrum_input::ArcState,
    },
    parsers::conundrum::{logic::object::object::ConundrumObject, rhai::rhai_value_format::format_float},
};

const DEFAULT_SAMPLES: u32 = 400;
const MAX_SAMPLES: u32 = 5_000;

/// ## X/Y/Z points
///
/// The data properties of 3D line and scatter plots:
///
/// - `x`, `y`, `z`: arrays or dataset columns. `z` can also be a function of x and y
///   (`z={(x, y) => x * y}`), called on the x and y arrays.
/// - `xt`, `yt`, `zt`: a parametric curve, functions of t over `tMin`..`tMax` (default 0..2π) in
///   `samples` steps (default 400).
/// - `xError`, `yError`, `zError`: error bars. See [`ErrorInput`].
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct XyzData {
    pub x: Option<PlotInput>,
    pub y: Option<PlotInput>,
    pub z: Option<PlotInput>,
    pub xt: Option<PlotInput>,
    pub yt: Option<PlotInput>,
    pub zt: Option<PlotInput>,
    pub t_min: f64,
    pub t_max: f64,
    pub samples: u32,
    pub x_error: Option<ErrorInput>,
    pub y_error: Option<ErrorInput>,
    pub z_error: Option<ErrorInput>,
    pub dataset: Option<String>,
}

pub struct XyzPoints {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    /// Plotly's `error_x`, `error_y` and `error_z`, where there are any.
    pub errors: Vec<(&'static str, Value)>,
}

impl XyzPoints {
    /// Adds the error bars to a trace.
    pub fn add_errors(&self, trace: &mut Value) {
        for (key, error) in &self.errors {
            trace[*key] = error.clone();
        }
    }
}

impl XyzData {
    pub fn from_props(props: &ConundrumObject, dataset: Option<String>) -> (XyzData, Option<String>) {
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
        let (x, y, z, xt, yt, zt) = (take("x"), take("y"), take("z"), take("xt"), take("yt"), take("zt"));
        let parametric = [&xt, &yt, &zt].iter().filter(|i| i.is_some()).count();
        let points = [&x, &y, &z].iter().filter(|i| i.is_some()).count();
        if problem.is_none() {
            if parametric > 0 && parametric < 3 {
                problem = Some("A 3D curve needs `xt`, `yt` and `zt`, each a function of t.".to_string());
            } else if parametric == 0 && points < 3 {
                problem = Some("Give the plot `x`, `y` and `z` (arrays, columns, or z as a function of x and y), or `xt`, `yt` and `zt`.".to_string());
            }
        }
        let mut error = |axis: char| {
            ErrorInput::from_props(props, axis, 1).unwrap_or_else(|e| {
                                                      problem.get_or_insert(e);
                                                      None
                                                  })
        };
        let (x_error, y_error, z_error) = (error('x'), error('y'), error('z'));
        let data = XyzData { x,
                             y,
                             z,
                             xt,
                             yt,
                             zt,
                             t_min: get_number(props, "tMin").unwrap_or(0.0),
                             t_max: get_number(props, "tMax").unwrap_or(std::f64::consts::TAU),
                             samples: get_number(props, "samples").map(|n| n.round().max(2.0) as u32)
                                                                  .unwrap_or(DEFAULT_SAMPLES)
                                                                  .clamp(2, MAX_SAMPLES),
                             x_error,
                             y_error,
                             z_error,
                             dataset };
        (data, problem)
    }

    pub fn inputs(&self) -> Vec<(&str, &PlotInput)> {
        let errors = [&self.x_error, &self.y_error, &self.z_error].into_iter().flatten().flat_map(ErrorInput::inputs);
        [("x", &self.x), ("y", &self.y), ("z", &self.z), ("xt", &self.xt), ("yt", &self.yt), ("zt", &self.zt)].into_iter()
                                                                                                           .filter_map(|(k, i)| i.as_ref().map(|i| (k, i)))
                                                                                                           .chain(errors.map(|input| ("error", input)))
                                                                                                           .collect()
    }

    pub fn resolve(&self, ctx: &PlotContext) -> Result<XyzPoints, String> {
        if let (Some(xt), Some(yt), Some(zt)) = (&self.xt, &self.yt, &self.zt) {
            let t = linspace(self.t_min, self.t_max, self.samples as usize);
            return Ok(XyzPoints { errors: self.errors(ctx, t.len())?,
                                  x: ctx.numbers("xt", xt, &[("t", &t)])?,
                                  y: ctx.numbers("yt", yt, &[("t", &t)])?,
                                  z: ctx.numbers("zt", zt, &[("t", &t)])? });
        }
        let (Some(x), Some(y), Some(z)) = (&self.x, &self.y, &self.z) else {
            return Err("Give the plot `x`, `y` and `z`, or `xt`, `yt` and `zt`.".to_string());
        };
        for (key, input) in [("x", x), ("y", y)] {
            if input.as_function().is_some() {
                return Err(format!("`{}` should be an array or a column. Only `z` can be a function (of x and y).", key));
            }
        }
        let x = ctx.numbers("x", x, &[])?;
        let y = ctx.numbers("y", y, &[])?;
        if x.len() != y.len() {
            return Err(format!("`x` has {} values and `y` has {}. They should match.", x.len(), y.len()));
        }
        let z = if z.as_function().is_some() {
            ctx.numbers("z", z, &[("x", &x), ("y", &y)])?
        } else {
            ctx.numbers("z", z, &[])?
        };
        Ok(XyzPoints { errors: self.errors(ctx, x.len())?,
                       x,
                       y,
                       z })
    }

    fn errors(&self, ctx: &PlotContext, points: usize) -> Result<Vec<(&'static str, Value)>, String> {
        let mut errors = Vec::new();
        for (key, axis, input) in [("error_x", 'x', &self.x_error), ("error_y", 'y', &self.y_error), ("error_z", 'z', &self.z_error)] {
            if let Some(input) = input {
                errors.push((key, input.resolve(ctx, &error_key(axis, 1, false), points)?));
            }
        }
        Ok(errors)
    }

    pub fn describe(&self) -> String {
        if let (Some(xt), Some(yt), Some(zt)) = (&self.xt, &self.yt, &self.zt) {
            return format!("x(t) = {}, y(t) = {}, z(t) = {} for t from {} to {}",
                           xt.describe(),
                           yt.describe(),
                           zt.describe(),
                           format_float(self.t_min),
                           format_float(self.t_max));
        }
        let part = |name: &str, input: &Option<PlotInput>| {
            input.as_ref().map(|i| format!("{} = {}", name, i.describe())).unwrap_or_default()
        };
        let dataset = self.dataset.as_ref().map(|d| format!(" from dataset `{}`", d)).unwrap_or_default();
        format!("{}, {}, {}{}", part("x", &self.x), part("y", &self.y), part("z", &self.z), dataset)
    }
}

/// The grid a surface is drawn over: `n` steps across each range.
pub fn surface_axes(x_range: (f64, f64), y_range: (f64, f64), n: usize) -> (Vec<f64>, Vec<f64>) {
    (linspace(x_range.0, x_range.1, n), linspace(y_range.0, y_range.1, n))
}
