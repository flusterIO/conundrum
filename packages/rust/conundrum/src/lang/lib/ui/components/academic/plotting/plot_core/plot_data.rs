use std::{collections::HashMap, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::{
    ecosystem::datasets::dataset_registry::{RegisteredDataset, dataset_for, missing_dataset_message},
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::academic::plotting::plot_core::{
            plot_array::{PlotArray, steps},
            prop_reader::PlotRange,
        },
        runtime::traits::conundrum_input::ArcState,
    },
    parsers::conundrum::{
        logic::{
            lambda::{LogicExpression, LogicLambda},
            object::object::ConundrumObject,
            token::ConundrumLogicToken,
        },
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
/// - `Array`: an n-dimensional array (`z={array("heat-grid")}`).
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
    Array(PlotArray),
}

/// The most points drawn from a one-dimensional array.
const MOST_POINTS: usize = 50_000;
/// The most values of an array in a plot that needs every one of them, such as a histogram.
const MOST_VALUES: usize = 200_000;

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
            ParsedElement::Logic(ConundrumLogicToken::NdArray(a)) => Ok(PlotInput::Array(a.clone())),
            ParsedElement::Logic(ConundrumLogicToken::Number(n)) => Ok(PlotInput::Numbers(vec![n.as_float()])),
            ParsedElement::Logic(ConundrumLogicToken::Expression(e)) => {
                Err(e.error.clone().unwrap_or_else(|| format!("`{}={{{}}}` wasn't evaluated.", key, e.source)))
            }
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
            PlotInput::Array(a) => format!("a {}", a),
        }
    }
}

/// Replaces every Rhai expression property (`x={x}`, `x={linspace(0.0, 1.0, 50)}`) with its
/// value, evaluated with the note's `<Logic>` variables in scope, so it reads like a literal: an
/// array, a number, or a string (a column name). One that fails keeps its error for `from_props`.
pub fn resolve_expressions(props: &ConundrumObject, res: &ArcState) {
    let expressions: Vec<(String, LogicExpression)> =
        props.data
             .iter()
             .filter_map(|entry| match entry.value() {
                 ParsedElement::Logic(ConundrumLogicToken::Expression(e)) if e.error.is_none() => {
                     Some((entry.key().clone(), e.clone()))
                 }
                 _ => None,
             })
             .collect();
    if expressions.is_empty() {
        return;
    }
    let runtime = res.read_arc().logic.clone();
    for (key, expression) in expressions {
        let token = runtime.eval_expression(&expression.source)
                           .and_then(|value| {
                               ConundrumLogicToken::from_dynamic(&value).ok_or_else(|| {
                                   format!("`{}={{{}}}` should give numbers, text or a column name, not {}.",
                                           key,
                                           expression.source,
                                           value.type_name())
                               })
                           })
                           .unwrap_or_else(|error| {
                               ConundrumLogicToken::Expression(LogicExpression { error: Some(error),
                                                                                 ..expression })
                           });
        props.data.insert(key, ParsedElement::Logic(token));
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

/// Every combination of the axes' values, as one array per axis. The first axis changes fastest.
pub fn grid_points(axes: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let points: usize = axes.iter().map(Vec::len).product();
    let mut repeat = 1;
    axes.iter()
        .map(|axis| {
            let column = (0..points).map(|i| axis[i / repeat % axis.len()]).collect();
            repeat *= axis.len();
            column
        })
        .collect()
}

/// What plot data is resolved against: the compiled plot functions and the plot's dataset.
pub struct PlotContext {
    compiled: Option<CompiledFunctions>,
    dataset: Option<Arc<RegisteredDataset>>,
    dataset_name: Option<String>,
    /// What's drawn of lists with these lengths: arrays too long to draw whole, and anything that
    /// goes with one.
    thinned: HashMap<usize, Vec<usize>>,
}

impl PlotContext {
    /// Compiles every function among `inputs` (`(property, input)`) against the note's `Logic`
    /// blocks, and looks up `dataset`. Long arrays among them are thinned.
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
            Some(name) => Some(dataset_for(res, name).ok_or_else(|| missing_dataset_message(res, name))?),
            None => None,
        };
        let thinned = inputs.iter()
                            .filter_map(|(_, input)| match input {
                                PlotInput::Array(array) => match array.shape.as_slice() {
                                    [length] if *length as usize > MOST_POINTS => Some(*length as usize),
                                    _ => None,
                                },
                                _ => None,
                            })
                            .map(|length| (length, steps(length, MOST_POINTS)))
                            .collect();
        Ok(PlotContext { compiled,
                         thinned,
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

    /// The part of a list that's drawn.
    fn thin<T: Clone>(&self, values: Vec<T>) -> Vec<T> {
        match self.thinned.get(&values.len()) {
            Some(places) => places.iter().map(|place| values[*place].clone()).collect(),
            None => values,
        }
    }

    /// The place of each number that [`PlotContext::numbers`] gives, counting from 0.
    pub fn places(&self, input: &PlotInput, drawn: usize) -> Vec<f64> {
        let length = match input {
            PlotInput::Array(array) => array.shape.first().map_or(0, |length| *length as usize),
            PlotInput::Numbers(numbers) => numbers.len(),
            PlotInput::Column(name) => self.column("", name).map_or(drawn, |values| values.len()),
            _ => drawn,
        };
        self.thin((0..length).map(|i| i as f64).collect())
    }

    /// Numbers from an input. Functions are called with `args`, one array per parameter.
    pub fn numbers(&self, key: &str, input: &PlotInput, args: &[(&str, &[f64])]) -> Result<Vec<f64>, String> {
        match input {
            PlotInput::Numbers(n) => Ok(self.thin(n.clone())),
            PlotInput::Column(name) => Ok(self.thin(self.column(key, name)?
                                                        .iter()
                                                        .map(|v| v.trim().parse::<f64>().unwrap_or(f64::NAN))
                                                        .collect())),
            PlotInput::Array(array) => {
                let values = array.numbers(key, 1)?;
                match self.thinned.get(&values.len()) {
                    Some(places) => Ok(places.iter().map(|place| values[[*place]]).collect()),
                    None if values.len() > MOST_VALUES => {
                        Err(format!("`{key}` is a {array}, and this plot uses every value it's given, up to 200,000. Pick part of it, like `a[0..200000]`."))
                    }
                    None => Ok(values.iter().copied().collect()),
                }
            }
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

    /// One number for each point, where `args` holds each point's position. A single number written
    /// in the note counts for every point.
    pub fn numbers_at(&self, key: &str, input: &PlotInput, args: &[(&str, &[f64])]) -> Result<Vec<f64>, String> {
        let points = args.first().map_or(0, |arg| arg.1.len());
        let values = self.numbers(key, input, args)?;
        match (input, values.len()) {
            (_, n) if n == points => Ok(values),
            (PlotInput::Numbers(_), 1) => Ok(vec![values[0]; points]),
            (_, n) => {
                let names: Vec<&str> = args.iter().map(|arg| arg.0).collect();
                Err(format!("`{key}` has {n} values, but there are {points} points. Give `{key}`, `{}` the same number of values.",
                            names.join("`, `")))
            }
        }
    }

    /// Where each point is, one array per axis: the arrays or columns `given`, or a grid with
    /// `samples` steps along each of the `ranges`.
    pub fn positions(&self,
                     keys: &[&str],
                     given: &[PlotInput],
                     ranges: &[PlotRange],
                     samples: u32)
                     -> Result<Vec<Vec<f64>>, String> {
        if given.is_empty() {
            return Ok(grid_points(&ranges.iter().map(|range| range.steps(samples)).collect::<Vec<_>>()));
        }
        let positions = keys.iter()
                            .zip(given)
                            .map(|(key, input)| self.numbers(key, input, &[]))
                            .collect::<Result<Vec<_>, _>>()?;
        if positions.iter().any(|axis| axis.len() != positions[0].len()) {
            let lengths: Vec<String> = positions.iter().map(|axis| axis.len().to_string()).collect();
            return Err(format!("`{}` should have the same number of values, but they have {}.",
                               keys.join("`, `"),
                               lengths.join(", ")));
        }
        Ok(positions)
    }

    /// Labels from an input: text, a column, or numbers written as text.
    pub fn labels(&self, key: &str, input: &PlotInput) -> Result<Vec<String>, String> {
        match input {
            PlotInput::Text(t) => Ok(self.thin(t.clone())),
            PlotInput::Column(name) => Ok(self.thin(self.column(key, name)?)),
            PlotInput::Numbers(_) | PlotInput::Array(_) => {
                Ok(self.numbers(key, input, &[])?.iter().map(|v| crate::parsers::conundrum::rhai::rhai_value_format::format_float(*v)).collect())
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

    use crate::{
        parsers::conundrum::logic::{bool::boolean::ConundrumBoolean, string::conundrum_string::ConundrumString},
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    /// A state whose note has `logic` as its only `<Logic>` block, and props holding `exprs`.
    fn resolved(logic: &str, exprs: &[(&str, &str)]) -> ConundrumObject {
        let input = wrap_test_conundrum_content("");
        let state = Arc::clone(&input.state);
        state.read_arc().logic.register_source(logic);
        let props = ConundrumObject::default();
        for (key, source) in exprs {
            props.data.insert(key.to_string(),
                              ParsedElement::Logic(ConundrumLogicToken::Expression(LogicExpression { source: source.to_string(),
                                                                                                     error: None })));
        }
        resolve_expressions(&props, &state);
        props
    }

    fn input(props: &ConundrumObject, key: &str) -> Result<PlotInput, String> {
        PlotInput::from_props(props, key).unwrap_or_else(|| panic!("has {}", key))
    }

    #[test]
    fn expressions_become_plot_inputs() {
        let props = resolved(
            "let xs = [1.0, 2.0, 3.0];\nlet ints = [1, 2];\nlet names = [\"a\", \"b\"];\nlet grid = [[1.0, 2.0], [3.0, 4.0]];\nlet col = \"speed\";\nlet n = 7;\nlet f = 2.5;",
            &[("xs", "xs"),
              ("ints", "ints"),
              ("names", "names"),
              ("grid", "grid"),
              ("col", "col"),
              ("n", "n"),
              ("f", "f"),
              ("squares", "xs.map(|v| v * v)"),
              ("empty", "[]")],
        );
        assert_eq!(input(&props, "xs"), Ok(PlotInput::Numbers(vec![1.0, 2.0, 3.0])));
        assert_eq!(input(&props, "ints"), Ok(PlotInput::Numbers(vec![1.0, 2.0])));
        assert_eq!(input(&props, "names"), Ok(PlotInput::Text(vec!["a".to_string(), "b".to_string()])));
        assert_eq!(input(&props, "grid"), Ok(PlotInput::Rows(vec![vec![1.0, 2.0], vec![3.0, 4.0]])));
        assert_eq!(input(&props, "col"), Ok(PlotInput::Column("speed".to_string())));
        assert_eq!(input(&props, "n"), Ok(PlotInput::Numbers(vec![7.0])));
        assert_eq!(input(&props, "f"), Ok(PlotInput::Numbers(vec![2.5])));
        assert_eq!(input(&props, "squares"), Ok(PlotInput::Numbers(vec![1.0, 4.0, 9.0])));
        assert_eq!(input(&props, "empty"), Ok(PlotInput::Numbers(Vec::new())));
        // Numbers read by the other plot properties work too.
        assert_eq!(get_number(&props, "n"), Some(7.0));
        assert_eq!(get_number(&props, "f"), Some(2.5));
    }

    #[test]
    fn expressions_that_fail_keep_their_error() {
        let props = resolved("let x = 1;",
                             &[("missing", "nope"),
                               ("unreadable", "1 +"),
                               ("unit", "()"),
                               ("math", "sym(\"v\")"),
                               ("map", "#{a: 1}"),
                               ("mixed", "[1, \"a\"]")]);
        for key in ["missing", "unreadable", "unit", "math", "map", "mixed"] {
            assert!(input(&props, key).is_err(), "{} should fail", key);
        }
        assert!(input(&props, "missing").unwrap_err().contains("nope"));
        // Values Rhai can't hand to a property at all.
        assert!(input(&props, "unit").unwrap_err().contains("should give numbers, text or a column name"));
        assert!(input(&props, "math").unwrap_err().contains("should give numbers, text or a column name"));
        // Values that are fine as properties, but aren't plot data.
        assert!(input(&props, "map").unwrap_err().contains("`map`"));
        assert!(input(&props, "mixed").unwrap_err().contains("only numbers or only strings"));
    }

    #[test]
    fn resolving_twice_changes_nothing() {
        let input_state = wrap_test_conundrum_content("");
        let state = Arc::clone(&input_state.state);
        state.read_arc().logic.register_source("let x = [1.0, 2.0];");
        let props = ConundrumObject::default();
        props.data.insert("x".into(),
                          ParsedElement::Logic(ConundrumLogicToken::Expression(LogicExpression { source: "x".into(),
                                                                                                 error: None })));
        props.data.insert("bad".into(),
                          ParsedElement::Logic(ConundrumLogicToken::Expression(LogicExpression { source: "nope".into(),
                                                                                                 error: None })));
        resolve_expressions(&props, &state);
        let bad_error = input(&props, "bad").unwrap_err();
        resolve_expressions(&props, &state);
        assert_eq!(input(&props, "x"), Ok(PlotInput::Numbers(vec![1.0, 2.0])));
        assert_eq!(input(&props, "bad").unwrap_err(), bad_error);
    }

    #[test]
    fn other_properties_are_left_alone() {
        let input_state = wrap_test_conundrum_content("");
        let state = Arc::clone(&input_state.state);
        let props = ConundrumObject::default();
        props.data.insert("s".into(), ParsedElement::Logic(ConundrumLogicToken::String(ConundrumString("x".into()))));
        props.data.insert("b".into(), ParsedElement::Logic(ConundrumLogicToken::Bool(ConundrumBoolean(true))));
        resolve_expressions(&props, &state);
        assert_eq!(input(&props, "s"), Ok(PlotInput::Column("x".to_string())));
        assert_eq!(get_bool(&props, "b"), Some(true));
    }

    #[test]
    fn spaces_values_evenly() {
        assert_eq!(linspace(0.0, 1.0, 5), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_eq!(linspace(2.0, 3.0, 1), vec![2.0]);
    }

    #[test]
    fn grids_hold_every_combination() {
        assert_eq!(grid_points(&[vec![0.0, 1.0], vec![5.0, 6.0]]), [vec![0.0, 1.0, 0.0, 1.0], vec![5.0, 5.0, 6.0, 6.0]]);
        let cube = grid_points(&[vec![0.0, 1.0], vec![0.0, 1.0], vec![0.0, 1.0]]);
        assert_eq!(cube[2], [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn function_names_are_rhai_identifiers() {
        assert_eq!(plot_fn_name("colorBy"), "__cdrm_plot_colorBy");
        assert_eq!(plot_fn_name("y-2"), "__cdrm_plot_y2");
    }
}
