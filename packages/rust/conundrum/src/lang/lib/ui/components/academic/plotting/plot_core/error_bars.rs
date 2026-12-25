use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::lib::ui::components::academic::plotting::plot_core::plot_data::{PlotContext, PlotInput},
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// ## Error bars
///
/// How uncertain each value of a series is: `yError={0.5}` for the same everywhere, an array with
/// one for each point, or a dataset column. `yErrorMinus` makes the lower side different. `x` and
/// `z` work the same way, and `yError2` … `yError9` go with `y2` … `y9`.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ErrorInput {
    pub plus: PlotInput,
    pub minus: Option<PlotInput>,
}

/// `yError`, or `yError2` for the second series.
pub fn error_key(axis: char, series: usize, minus: bool) -> String {
    let side = if minus { "Minus" } else { "" };
    if series == 1 { format!("{axis}Error{side}") } else { format!("{axis}Error{side}{series}") }
}

/// How far the bars go on one side: the same for every point, or one each.
enum Lengths {
    Same(f64),
    Each(Vec<f64>),
}

impl Lengths {
    fn each(&self, points: usize) -> Vec<f64> {
        match self {
            Lengths::Same(n) => vec![*n; points],
            Lengths::Each(n) => n.clone(),
        }
    }
}

impl ErrorInput {
    /// The error bars of the `series`th series (from 1) along `axis` (`'x'`, `'y'` or `'z'`).
    pub fn from_props(props: &ConundrumObject, axis: char, series: usize) -> Result<Option<ErrorInput>, String> {
        let read = |minus: bool| -> Result<Option<PlotInput>, String> {
            let key = error_key(axis, series, minus);
            match PlotInput::from_props(props, &key) {
                None => Ok(None),
                Some(Ok(input @ (PlotInput::Numbers(_) | PlotInput::Array(_) | PlotInput::Column(_)))) => Ok(Some(input)),
                Some(Ok(_)) => Err(format!("`{key}` should be a number, like {key}={{0.5}}, an array with one for each point, or the name of a dataset column.")),
                Some(Err(problem)) => Err(problem),
            }
        };
        match (read(false)?, read(true)?) {
            (Some(plus), minus) => Ok(Some(ErrorInput { plus, minus })),
            (None, None) => Ok(None),
            (None, Some(_)) => Err(format!("`{}` is the lower side of an error bar. Add `{}` for the upper side.",
                                           error_key(axis, series, true),
                                           error_key(axis, series, false))),
        }
    }

    pub fn inputs(&self) -> impl Iterator<Item = &PlotInput> {
        [Some(&self.plus), self.minus.as_ref()].into_iter().flatten()
    }

    /// Plotly's `error_x`, `error_y` or `error_z` for a series of `points` points. `key` is the
    /// property it came from.
    pub fn resolve(&self, ctx: &PlotContext, key: &str, points: usize) -> Result<Value, String> {
        let read = |key: &str, input: &PlotInput| -> Result<Lengths, String> {
            let values = ctx.numbers(key, input, &[])?;
            if values.iter().any(|v| *v < 0.0) {
                return Err(format!("`{key}` has a negative value. Error bars are lengths, so write how far they go as a positive number."));
            }
            match (input, values.as_slice()) {
                (PlotInput::Numbers(_), [same]) => Ok(Lengths::Same(*same)),
                _ if values.len() == points => Ok(Lengths::Each(values)),
                _ => Err(format!("`{key}` has {} values, but there are {points} points. Give one for each point, or a single number for all of them.",
                                 values.len())),
            }
        };
        let plus = read(key, &self.plus)?;
        let minus_key = key.replacen("Error", "ErrorMinus", 1);
        let minus = self.minus.as_ref().map(|input| read(&minus_key, input)).transpose()?;
        Ok(match (&plus, &minus) {
            (Lengths::Same(plus), None) => json!({ "type": "constant", "value": plus }),
            (Lengths::Same(plus), Some(Lengths::Same(minus))) => {
                json!({ "type": "constant", "value": plus, "valueminus": minus, "symmetric": false })
            }
            // A missing value is NaN, which JSON writes as null. `plot_theme.ts` turns it back, since
            // Plotly reads null as a length of 0.
            (Lengths::Each(plus), None) => json!({ "type": "data", "array": plus, "symmetric": true }),
            (plus, Some(minus)) => {
                json!({ "type": "data", "array": plus.each(points), "arrayminus": minus.each(points), "symmetric": false })
            }
        })
    }
}
