use serde::{Deserialize, Serialize};

use crate::{
    lang::lib::ui::components::academic::plotting::plot_core::plot_data::{
        PlotInput, get_bool, get_number, get_string, linspace,
    },
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// The values an axis or parameter runs over.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PlotRange {
    pub min: f64,
    pub max: f64,
}

impl PlotRange {
    pub fn steps(&self, samples: u32) -> Vec<f64> {
        linspace(self.min, self.max, samples as usize)
    }
}

/// Reads a plot's properties, keeping the first problem to show in place of the plot.
pub struct PropReader<'a> {
    props: &'a ConundrumObject,
    problem: Option<String>,
}

impl<'a> PropReader<'a> {
    pub fn new(props: &'a ConundrumObject) -> Self {
        Self { props, problem: None }
    }

    /// The first problem found, if any.
    pub fn finish(self) -> Option<String> {
        self.problem
    }

    pub fn fail(&mut self, problem: impl Into<String>) {
        if self.problem.is_none() {
            self.problem = Some(problem.into());
        }
    }

    pub fn input(&mut self, key: &str) -> Option<PlotInput> {
        match PlotInput::from_props(self.props, key)? {
            Ok(input) => Some(input),
            Err(problem) => {
                self.fail(problem);
                None
            }
        }
    }

    /// An input the plot can't do without. `example` is a whole property, like `z={(x, y) => x * y}`.
    pub fn required(&mut self, key: &str, example: &str) -> Option<PlotInput> {
        let input = self.input(key);
        if input.is_none() {
            self.fail(format!("Give the plot `{key}`, like {example}."));
        }
        input
    }

    /// An array or a dataset column, not a function.
    pub fn data(&mut self, key: &str) -> Option<PlotInput> {
        let input = self.input(key)?;
        if input.as_function().is_some() {
            self.fail(format!("`{key}` should be an array, like {key}={{[1, 2, 3]}}, or the name of a dataset column."));
            return None;
        }
        Some(input)
    }

    /// Where the points are, one input for each name: all of them, or none for a grid.
    pub fn positions(&mut self, keys: &[&str]) -> Vec<PlotInput> {
        let given: Vec<Option<PlotInput>> = keys.iter().map(|key| self.data(key)).collect();
        if given.iter().any(Option::is_some) {
            if let Some(missing) = given.iter().position(Option::is_none) {
                self.fail(format!("Points need all of `{}`. Add `{}`.", keys.join("`, `"), keys[missing]));
                return Vec::new();
            }
        }
        given.into_iter().flatten().collect()
    }

    pub fn number(&self, key: &str) -> Option<f64> {
        get_number(self.props, key)
    }

    pub fn text(&self, key: &str) -> Option<String> {
        get_string(self.props, key)
    }

    pub fn flag(&self, key: &str, default: bool) -> bool {
        get_bool(self.props, key).unwrap_or(default)
    }

    pub fn is_flag(&self, key: &str) -> bool {
        get_bool(self.props, key).is_some()
    }

    /// `xMin` and `xMax`, for the axis `x`.
    pub fn range(&mut self, axis: &str, min: f64, max: f64) -> PlotRange {
        let (given_min, given_max) = self.given_range(axis);
        self.checked_range(axis, given_min.unwrap_or(min), given_max.unwrap_or(max))
    }

    /// The same for an axis with `length` values from an array, which counts from 0 when neither
    /// is given.
    pub fn range_of(&mut self, axis: &str, length: usize) -> PlotRange {
        let last = length.max(2) as f64 - 1.0;
        let (min, max) = match self.given_range(axis) {
            (None, None) => (0.0, last),
            (Some(min), None) => (min, min + last),
            (None, Some(max)) => (max - last, max),
            (Some(min), Some(max)) => (min, max),
        };
        self.checked_range(axis, min, max)
    }

    fn given_range(&self, axis: &str) -> (Option<f64>, Option<f64>) {
        (self.number(&format!("{axis}Min")), self.number(&format!("{axis}Max")))
    }

    fn checked_range(&mut self, axis: &str, min: f64, max: f64) -> PlotRange {
        let range = PlotRange { min, max };
        if range.max <= range.min || !range.min.is_finite() || !range.max.is_finite() {
            self.fail(format!("`{axis}Max` must be greater than `{axis}Min`."));
        }
        range
    }

    /// The steps along each axis, held to at least 2 and at most `max`.
    pub fn samples(&self, default: u32, max: u32) -> u32 {
        self.number("samples").map_or(default, |n| n.round().max(2.0) as u32).clamp(2, max)
    }
}
