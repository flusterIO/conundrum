use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{
    ecosystem::datasets::dataset_registry::{RegisteredDataset, get_dataset, registered_dataset_names},
    lang::{elements::parsed_elements::ParsedElement, runtime::traits::conundrum_input::ArcState},
    parsers::conundrum::{
        logic::{lambda::LogicLambda, object::object::ConundrumObject, token::ConundrumLogicToken},
        rhai::logic_runtime::CompiledFunctions,
    },
};

/// ## Plot inputs
///
/// The data a plot property can hold:
///
/// - `Function`: an arrow function, run in the note's Rhai runtime (`y={(x) => sin(x)}`). It's
///   called once with whole arrays, numpy style, and once per point if it only handles numbers.
/// - `Numbers` / `Text`: an array written inline (`y={[1, 4, 9]}`, `labels={["a", "b"]}`).
/// - `Rows`: an array of number arrays, for grids (`z={[[1, 2], [3, 4]]}`).
/// - `Column`: a string naming a column of the plot's dataset (`data="trial" y="speed"`).
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", content = "value")]
pub enum PlotInput {
    Function(LogicLambda),
    Numbers(Vec<f64>),
    Text(Vec<String>),
    Rows(Vec<Vec<f64>>),
    Column(String),
}

impl PlotInput {
    /// The input in property `key`: `None` if it's absent, an error if it can't be plot data.
    pub fn from_props(props: &ConundrumObject, key: &str) -> Option<Result<PlotInput, String>> {
        let entry = props.data.get(key)?;
        let input = match entry.value() {
            ParsedElement::Logic(ConundrumLogicToken::Lambda(l)) => Ok(PlotInput::Function(l.clone())),
            ParsedElement::Logic(ConundrumLogicToken::Array(a)) => {
                if a.0.is_empty() {
                    Ok(PlotInput::Numbers(Vec::new()))
                } else if let Some(numbers) = a.as_numbers() {
                    Ok(PlotInput::Numbers(numbers))
                } else if let Some(text) = a.as_strings() {
                    Ok(PlotInput::Text(text))
                } else if let Some(rows) = a.as_number_rows() {
                    Ok(PlotInput::Rows(rows))
                } else {
                    Err(format!("`{}` should hold only numbers or only strings, like {}={{[1, 2, 3]}}.", key, key))
                }
            }
            ParsedElement::Logic(ConundrumLogicToken::Number(n)) => Ok(PlotInput::Numbers(vec![n.as_float()])),
            _ => match props.get_string(key, None) {
                Ok(s) => Ok(PlotInput::Column(s.0.trim().to_string())),
                Err(_) => Err(format!("`{}` should be a function, an array, or the name of a dataset column.", key)),
            },
        };
        Some(input)
    }

    pub fn as_function(&self) -> Option<&LogicLambda> {
        match self {
            PlotInput::Function(l) => Some(l),
            _ => None,
        }
    }

    /// The input as written, for text output.
    pub fn describe(&self) -> String {
        match self {
            PlotInput::Function(l) => l.source(),
            PlotInput::Numbers(n) => format!("{} values", n.len()),
            PlotInput::Text(t) => format!("{} labels", t.len()),
            PlotInput::Rows(r) => format!("a {}×{} grid", r.len(), r.first().map(|row| row.len()).unwrap_or(0)),
            PlotInput::Column(c) => format!("column `{}`", c),
        }
    }
}

/// The Rhai name of the function in property `key`.
pub fn plot_fn_name(key: &str) -> String {
    format!("__cdrm_plot_{}", key.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>())
}

/// `n` evenly spaced values from `min` to `max`.
pub fn linspace(min: f64, max: f64, n: usize) -> Vec<f64> {
    match n {
        0 => Vec::new(),
        1 => vec![min],
        _ => (0..n).map(|k| min + (max - min) * k as f64 / (n - 1) as f64).collect(),
    }
}

/// What plot data is resolved against: the compiled plot functions and the plot's dataset.
pub struct PlotContext {
    compiled: Option<CompiledFunctions>,
    dataset: Option<Arc<RegisteredDataset>>,
    dataset_name: Option<String>,
}

impl PlotContext {
    /// Compiles every function among `inputs` (`(property, input)`) against the note's `Logic`
    /// blocks, and looks up `dataset`.
    pub fn new(res: &ArcState, dataset: Option<&str>, inputs: &[(&str, &PlotInput)]) -> Result<PlotContext, String> {
        let functions: Vec<String> = inputs.iter()
                                           .filter_map(|(key, input)| input.as_function().map(|l| l.to_rhai_fn(&plot_fn_name(key))))
                                           .collect();
        let compiled = if functions.is_empty() {
            None
        } else {
            let runtime = res.read_arc().logic.clone();
            Some(runtime.compile_with_library(&functions.join("\n"))?)
        };
        let registered = match dataset {
            Some(name) => Some(get_dataset(name).ok_or_else(|| {
                                                   let known = registered_dataset_names();
                                                   if known.is_empty() {
                                                       format!("There's no dataset named `{}`. Add `{}.csv` next to the note, or import it in Fluster.", name, name)
                                                   } else {
                                                       format!("There's no dataset named `{}`. Datasets: {}.", name, known.join(", "))
                                                   }
                                               })?),
            None => None,
        };
        Ok(PlotContext { compiled,
                         dataset: registered,
                         dataset_name: dataset.map(str::to_string) })
    }

    fn column(&self, key: &str, name: &str) -> Result<Vec<String>, String> {
        let Some(registered) = &self.dataset else {
            return Err(format!("`{}=\"{}\"` names a column, but the plot has no dataset. Add data=\"<dataset name>\".", key, name));
        };
        registered.dataset
                  .column(name)
                  .map(|c| c.values.clone())
                  .ok_or_else(|| {
                      format!("The dataset `{}` has no column `{}`. Its columns: {}.",
                              self.dataset_name.clone().unwrap_or_default(),
                              name,
                              registered.dataset.column_names().join(", "))
                  })
    }

    /// Numbers from an input. Functions are called with `args`, one array per parameter.
    pub fn numbers(&self, key: &str, input: &PlotInput, args: &[(&str, &[f64])]) -> Result<Vec<f64>, String> {
        match input {
            PlotInput::Numbers(n) => Ok(n.clone()),
            PlotInput::Column(name) => Ok(self.column(key, name)?
                                              .iter()
                                              .map(|v| v.trim().parse::<f64>().unwrap_or(f64::NAN))
                                              .collect()),
            PlotInput::Text(_) => Err(format!("`{}` should hold numbers.", key)),
            PlotInput::Rows(_) => Err(format!("`{}` should be a flat list of numbers, not a grid.", key)),
            PlotInput::Function(lambda) => {
                if lambda.params.len() != args.len() {
                    let names: Vec<&str> = args.iter().map(|a| a.0).collect();
                    return Err(format!("`{}` should take {} ({}), like {}={{({}) => …}}.",
                                       key,
                                       match args.len() {
                                           1 => "one parameter".to_string(),
                                           n => format!("{} parameters", n),
                                       },
                                       names.join(", "),
                                       key,
                                       names.join(", ")));
                }
                let compiled = self.compiled
                                   .as_ref()
                                   .ok_or_else(|| format!("`{}` wasn't compiled.", key))?;
                let inputs: Vec<&[f64]> = args.iter().map(|a| a.1).collect();
                compiled.call_vectorized(&plot_fn_name(key), &inputs)
                        .map_err(|e| format!("{} failed: {}", lambda.source(), e))
            }
        }
    }

    /// Labels from an input: text, a column, or numbers written as text.
    pub fn labels(&self, key: &str, input: &PlotInput) -> Result<Vec<String>, String> {
        match input {
            PlotInput::Text(t) => Ok(t.clone()),
            PlotInput::Column(name) => self.column(key, name),
            PlotInput::Numbers(n) => {
                Ok(n.iter().map(|v| crate::parsers::conundrum::rhai::rhai_value_format::format_float(*v)).collect())
            }
            _ => Err(format!("`{}` should be a list of labels, like {}={{[\"a\", \"b\"]}}, or a column name.", key, key)),
        }
    }

    /// A grid of numbers: rows written inline, or a function of `x` and `y` over the given axes.
    pub fn grid(&self, key: &str, input: &PlotInput, x: &[f64], y: &[f64]) -> Result<Vec<Vec<f64>>, String> {
        match input {
            PlotInput::Rows(rows) => Ok(rows.clone()),
            PlotInput::Function(_) => {
                // Every (x, y) pair, row by row (one row per y), in one call.
                let xs: Vec<f64> = y.iter().flat_map(|_| x.iter().copied()).collect();
                let ys: Vec<f64> = y.iter().flat_map(|yv| std::iter::repeat_n(*yv, x.len())).collect();
                let z = self.numbers(key, input, &[("x", &xs), ("y", &ys)])?;
                Ok(z.chunks(x.len().max(1)).map(|row| row.to_vec()).collect())
            }
            _ => Err(format!("`{}` should be a function of x and y, like {}={{(x, y) => x * y}}, or rows of numbers.", key, key)),
        }
    }
}

/// A number property, accepting quoted numbers too (`xMin="-2"`).
pub fn get_number(props: &ConundrumObject, key: &str) -> Option<f64> {
    if let Ok(n) = props.get_number(key, None) {
        return Some(n.as_float());
    }
    props.get_string(key, None).ok().and_then(|s| s.0.trim().parse::<f64>().ok())
}

pub fn get_string(props: &ConundrumObject, key: &str) -> Option<String> {
    props.get_string(key, None).ok().map(|s| s.0).filter(|s| !s.trim().is_empty())
}

/// A boolean property. A bare flag (`<LinePlot area />`) is `true`.
pub fn get_bool(props: &ConundrumObject, key: &str) -> Option<bool> {
    props.get_boolean(key, None).ok().map(|b| b.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_values_evenly() {
        assert_eq!(linspace(0.0, 1.0, 5), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_eq!(linspace(2.0, 3.0, 1), vec![2.0]);
    }

    #[test]
    fn function_names_are_rhai_identifiers() {
        assert_eq!(plot_fn_name("colorBy"), "__cdrm_plot_colorBy");
        assert_eq!(plot_fn_name("y-2"), "__cdrm_plot_y2");
    }
}
