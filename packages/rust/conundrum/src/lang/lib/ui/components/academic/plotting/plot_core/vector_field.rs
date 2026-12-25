//! What `VectorFieldPlot` and `QuiverPlot` share: reading a field, normalizing it, and sorting its
//! arrows into bands of color, since Plotly can't color one trace of arrows by a number of ours.

use serde::{Deserialize, Serialize};

use crate::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::{
            plot_array::{ArrayGrid, axis_lengths},
            plot_data::{PlotContext, PlotInput},
            prop_reader::{PlotRange, PropReader},
        },
        runtime::traits::conundrum_input::ArcState,
    },
    parsers::conundrum::{color::conundrum_color::ConundrumColor, rhai::rhai_value_format::format_float},
};

/// Enough that neighboring bands look like one smooth scale.
pub const COLOR_BANDS: usize = 24;
/// How much of the room between grid points the longest arrow takes.
const FILL: f64 = 0.9;

const AXES: [&str; 3] = ["x", "y", "z"];
const COMPONENTS: [&str; 3] = ["u", "v", "w"];

/// ## Vector field data
///
/// - `u`, `v` (and `w` in 3D): the components, as functions of the position, arrays or columns.
/// - `x`, `y` (and `z`): where the arrows are, for arrays. Functions use a grid over `xMin` … `zMax`
///   with `samples` steps along each axis.
/// - `normalize`: draws every arrow the same length, 1 or the number given.
/// - `color`: a number for each arrow. Its magnitude before normalizing by default.
/// - `scale`: how long a magnitude of 1 is drawn. `colorbar`: on by default.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct VectorFieldData {
    /// `u`, `v`, and `w` in 3D.
    pub components: Vec<PlotInput>,
    /// `x`, `y`, and `z` in 3D. Empty for a grid.
    pub positions: Vec<PlotInput>,
    pub ranges: Vec<PlotRange>,
    pub samples: u32,
    /// The length every vector is given.
    pub normalize: Option<f64>,
    pub color: Option<PlotInput>,
    pub scale: Option<f64>,
    pub colorbar: bool,
    pub dataset: Option<String>,
}

/// One arrow. In 2D, z is 0.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldVector {
    pub at: [f64; 3],
    /// Normalized, if the plot asks for it.
    pub vector: [f64; 3],
    /// As it was given.
    pub raw: [f64; 3],
    /// The length of `raw`.
    pub magnitude: f64,
    pub color: f64,
}

/// A field ready to draw.
pub struct Field {
    pub vectors: Vec<FieldVector>,
    /// The drawn length of a magnitude of 1.
    pub scale: f64,
    /// Whether the colors are something other than the magnitude.
    colored: bool,
}

/// The vectors with their magnitudes and colors, normalized to a length if there is one. Zero and
/// missing vectors have no direction, so they're left out, and don't count towards the colors.
pub fn field_vectors(at: &[[f64; 3]],
                     raw: &[[f64; 3]],
                     normalize: Option<f64>,
                     color: Option<&[f64]>)
                     -> Result<Vec<FieldVector>, String> {
    if let Some(color) = color {
        if color.len() != raw.len() {
            return Err(format!("`color` has {} values, but there are {} vectors. Give one number for each.",
                               color.len(),
                               raw.len()));
        }
    }
    Ok(at.iter()
         .zip(raw)
         .enumerate()
         .filter_map(|(i, (at, raw))| {
             // `hypot` stays exact where squares would overflow or vanish.
             let magnitude = raw[0].hypot(raw[1]).hypot(raw[2]);
             let color = color.map_or(magnitude, |c| c[i]);
             let usable = magnitude > 0.0 && magnitude.is_finite() && color.is_finite() && at.iter().all(|n| n.is_finite());
             usable.then(|| FieldVector { at: *at,
                                          vector: match normalize {
                                              Some(length) => raw.map(|n| n / magnitude * length),
                                              None => *raw,
                                          },
                                          raw: *raw,
                                          magnitude,
                                          color })
         })
         .collect())
}

/// The smallest and largest color, or `None` when they're all the same. Arithmetic leaves equal
/// magnitudes a hair apart, and that isn't a difference to show.
pub fn color_range(vectors: &[FieldVector]) -> Option<(f64, f64)> {
    let (min, max) =
        vectors.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), v| (min.min(v.color), max.max(v.color)));
    (max - min > 1e-9 * min.abs().max(max.abs())).then_some((min, max))
}

/// The vectors sorted into bands of similar color, with each band's place on the color scale from 0
/// to 1. Empty bands are left out.
pub fn color_bands(vectors: &[FieldVector]) -> Vec<(f64, Vec<&FieldVector>)> {
    let Some((min, max)) = color_range(vectors) else {
        return if vectors.is_empty() { Vec::new() } else { vec![(0.5, vectors.iter().collect())] };
    };
    let mut bands: Vec<Vec<&FieldVector>> = vec![Vec::new(); COLOR_BANDS];
    for vector in vectors {
        let place = (vector.color - min) / (max - min);
        bands[((place * COLOR_BANDS as f64) as usize).min(COLOR_BANDS - 1)].push(vector);
    }
    bands.into_iter()
         .enumerate()
         .filter(|(_, band)| !band.is_empty())
         .map(|(i, band)| (i as f64 / (COLOR_BANDS - 1) as f64, band))
         .collect()
}

/// The drawn length of a magnitude of 1: `scale` if it's set, the true length for normalized
/// vectors, and otherwise what keeps the longest arrow inside its own `spacing`.
pub fn drawn_scale(vectors: &[FieldVector], scale: Option<f64>, normalize: Option<f64>, spacing: f64) -> f64 {
    if let Some(scale) = scale {
        return scale;
    }
    if normalize.is_some() {
        return 1.0;
    }
    let largest = vectors.iter().map(|v| v.magnitude).fold(0.0, f64::max);
    if largest > 0.0 && spacing > 0.0 { FILL * spacing / largest } else { 1.0 }
}

/// About how far apart scattered points are: the side of the box each would have to itself.
fn spacing_of(positions: &[Vec<f64>]) -> f64 {
    let lengths: Vec<f64> = positions.iter()
                                     .filter_map(|axis| {
                                         let finite = || axis.iter().copied().filter(|n| n.is_finite());
                                         let length = finite().fold(f64::NEG_INFINITY, f64::max) - finite().fold(f64::INFINITY, f64::min);
                                         (length.is_finite() && length > 0.0).then_some(length)
                                     })
                                     .collect();
    if lengths.is_empty() {
        return 1.0;
    }
    (lengths.iter().product::<f64>() / positions[0].len() as f64).powf(1.0 / lengths.len() as f64)
}

/// A number with four significant digits, for hovering.
fn short(n: f64) -> String {
    if n == 0.0 || !n.is_finite() {
        return format_float(n);
    }
    let digits = 10f64.powi(3 - n.abs().log10().floor() as i32);
    let rounded = (n * digits).round() / digits;
    format_float(if rounded.is_finite() { rounded } else { n })
}

impl VectorFieldData {
    /// Reads the properties for a field in `dimensions` (2 or 3).
    pub fn from_props(read: &mut PropReader,
                      dimensions: usize,
                      samples: u32,
                      max_samples: u32,
                      dataset: Option<String>)
                      -> VectorFieldData {
        let params = AXES[..dimensions].join(", ");
        let components: Vec<PlotInput> =
            COMPONENTS[..dimensions].iter()
                                    .filter_map(|key| read.required(key, &format!("{key}={{({params}) => x - y}}")))
                                    .collect();
        let normalize = match read.number("normalize") {
            Some(length) if length > 0.0 && length.is_finite() => Some(length),
            Some(_) => {
                read.fail("`normalize` should be a length above 0, like normalize={1}, or just normalize.");
                None
            }
            None => read.flag("normalize", false).then_some(1.0),
        };
        let scale = read.number("scale");
        if scale.is_some_and(|scale| scale <= 0.0 || !scale.is_finite()) {
            read.fail("`scale` should be above 0, like scale={0.5}.");
        }
        // `color="#e11d48"` is the theme's base color, as in every plot. Any other text is a column.
        let color = read.input("color").filter(|input| match input {
                                           PlotInput::Column(name) => ConundrumColor::try_from(name.clone()).is_err(),
                                           _ => true,
                                       });
        let lengths = axis_lengths(components.iter().chain(&color), dimensions);
        let ranges = AXES[..dimensions].iter()
                                       .enumerate()
                                       .map(|(i, axis)| match &lengths {
                                           Some(lengths) => read.range_of(axis, lengths[i]),
                                           None => read.range(axis, -5.0, 5.0),
                                       })
                                       .collect();
        VectorFieldData { components,
                          positions: read.positions(&AXES[..dimensions]),
                          ranges,
                          samples: read.samples(samples, max_samples),
                          normalize,
                          color,
                          scale,
                          colorbar: read.flag("colorbar", true),
                          dataset }
    }

    /// Draws at most `max_samples` steps of an array along each axis.
    pub fn resolve(&self, res: &ArcState, max_samples: u32) -> Result<Field, String> {
        let dimensions = self.components.len();
        let axes = &AXES[..dimensions];
        let mut inputs: Vec<(&str, &PlotInput)> = COMPONENTS.into_iter().zip(&self.components).collect();
        inputs.extend(self.color.iter().map(|color| ("color", color)));
        let grid = ArrayGrid::of(&inputs, &self.positions, dimensions, max_samples)?;
        inputs.extend(axes.iter().copied().zip(&self.positions));
        let ctx = PlotContext::new(res, self.dataset.as_deref(), &inputs)?;
        let positions = match &grid {
            Some(grid) => grid.positions(&self.ranges),
            None => ctx.positions(axes, &self.positions, &self.ranges, self.samples)?,
        };
        let args: Vec<(&str, &[f64])> = axes.iter().copied().zip(positions.iter().map(Vec::as_slice)).collect();
        let components = COMPONENTS.into_iter()
                                   .zip(&self.components)
                                   .map(|(key, input)| match (&grid, input) {
                                       (Some(grid), PlotInput::Array(array)) => grid.numbers(key, array),
                                       _ => ctx.numbers_at(key, input, &args),
                                   })
                                   .collect::<Result<Vec<_>, _>>()?;
        let color = self.color
                        .as_ref()
                        .map(|input| match (&grid, input) {
                            (Some(grid), PlotInput::Array(array)) => grid.numbers("color", array),
                            _ => ctx.numbers("color", input, &args),
                        })
                        .transpose()?;

        let points = positions.first().map_or(0, Vec::len);
        let rows = |columns: &[Vec<f64>]| -> Vec<[f64; 3]> {
            (0..points).map(|i| [0, 1, 2].map(|axis| columns.get(axis).map_or(0.0, |column| column[i]))).collect()
        };
        let vectors = field_vectors(&rows(&positions), &rows(&components), self.normalize, color.as_deref())?;
        if vectors.is_empty() {
            return Err("Every vector is zero or missing, so there's nothing to draw.".to_string());
        }
        let spacing = if self.positions.is_empty() {
            let sides = grid.as_ref().map_or_else(|| vec![self.samples as usize; dimensions], ArrayGrid::sides);
            self.ranges
                .iter()
                .zip(sides)
                .map(|(range, side)| (range.max - range.min) / (side.max(2) - 1) as f64)
                .fold(f64::INFINITY, f64::min)
        } else {
            spacing_of(&positions)
        };
        Ok(Field { scale: drawn_scale(&vectors, self.scale, self.normalize, spacing),
                   vectors,
                   colored: color.is_some() })
    }

    /// Whether `color` names a column, which the theme would report as an unknown color.
    pub fn colored_by_column(&self) -> bool {
        matches!(self.color, Some(PlotInput::Column(_)))
    }

    /// What's plotted, for text output.
    pub fn describe(&self) -> String {
        let components: Vec<String> =
            COMPONENTS.iter().zip(&self.components).map(|(key, input)| format!("{key} = {}", input.describe())).collect();
        let normalized = match self.normalize {
            Some(length) => format!(", every vector drawn {} long", format_float(length)),
            None => String::new(),
        };
        let colored = self.color.as_ref().map(|c| format!(", colored by {}", c.describe())).unwrap_or_default();
        format!("{}{}{}", components.join(", "), normalized, colored)
    }
}

impl Field {
    /// What hovering over an arrow shows, in Plotly's HTML.
    pub fn hover(&self, vector: &FieldVector, dimensions: usize) -> String {
        let row = |names: &[&str], values: &[f64; 3]| -> String {
            names[..dimensions].iter().zip(values).map(|(name, n)| format!("{name}: {}", short(*n))).collect::<Vec<_>>().join(", ")
        };
        let mut text = format!("{}<br>{}<br>magnitude: {}",
                               row(&AXES, &vector.at),
                               row(&COMPONENTS, &vector.raw),
                               short(vector.magnitude));
        if self.colored {
            text += &format!("<br>color: {}", short(vector.color));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vectors(raw: &[[f64; 3]], normalize: Option<f64>, color: Option<&[f64]>) -> Vec<FieldVector> {
        field_vectors(&vec![[0.0; 3]; raw.len()], raw, normalize, color).unwrap()
    }

    #[test]
    fn normalizes_and_keeps_the_magnitude() {
        let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12);
        let one = &vectors(&[[3.0, 4.0, 0.0]], Some(1.0), None)[0];
        assert!(near(one.vector, [0.6, 0.8, 0.0]), "{one:?}");
        assert_eq!((one.magnitude, one.color, one.raw), (5.0, 5.0, [3.0, 4.0, 0.0]));
        assert!(near(vectors(&[[3.0, 4.0, 0.0]], Some(2.0), None)[0].vector, [1.2, 1.6, 0.0]));
        assert_eq!(vectors(&[[3.0, 4.0, 0.0]], None, None)[0].vector, [3.0, 4.0, 0.0]);
    }

    #[test]
    fn leaves_out_vectors_with_no_direction() {
        let raw = [[1.0, 0.0, 0.0], [0.0; 3], [f64::NAN, 1.0, 0.0], [f64::INFINITY, 0.0, 0.0], [3.0, 0.0, 0.0]];
        let kept = vectors(&raw, Some(1.0), None);
        assert_eq!(kept.len(), 2);
        assert_eq!(color_range(&kept), Some((1.0, 3.0)));
    }

    #[test]
    fn colors_match_the_vectors() {
        let colored = vectors(&[[1.0, 0.0, 0.0], [0.0; 3], [2.0, 0.0, 0.0]], None, Some(&[7.0, 100.0, 9.0]));
        assert_eq!(colored.iter().map(|v| v.color).collect::<Vec<_>>(), [7.0, 9.0]);
        let problem = field_vectors(&[[0.0; 3]; 3], &[[1.0; 3]; 3], None, Some(&[1.0, 2.0])).unwrap_err();
        assert!(problem.contains("2 values") && problem.contains("3 vectors"), "{problem}");
    }

    #[test]
    fn bands_cover_the_scale() {
        let raw: Vec<[f64; 3]> = (1..=100).map(|n| [n as f64, 0.0, 0.0]).collect();
        let all = vectors(&raw, None, None);
        let bands = color_bands(&all);
        assert_eq!(bands.len(), COLOR_BANDS);
        assert_eq!((bands[0].0, bands[COLOR_BANDS - 1].0), (0.0, 1.0));
        assert_eq!(bands.iter().map(|(_, band)| band.len()).sum::<usize>(), 100);
        let same = vectors(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], None, None);
        let bands = color_bands(&same);
        assert_eq!((bands.len(), bands[0].0, bands[0].1.len()), (1, 0.5, 2));
    }

    #[test]
    fn rounding_is_not_a_range_of_colors() {
        // Every vector has length 1, give or take the last digit.
        let raw: Vec<[f64; 3]> = (1..=200).map(|n| {
                                              let (x, y) = (n as f64 / 7.0, 5.0 - n as f64 / 11.0);
                                              let r = (x * x + y * y).sqrt();
                                              [x / r, y / r, 0.0]
                                          })
                                          .collect();
        let all = vectors(&raw, None, None);
        assert!(all.iter().any(|v| v.magnitude != all[0].magnitude), "The lengths differ in their last digit");
        assert_eq!(color_range(&all), None);
        assert_eq!(color_bands(&all).len(), 1);
    }

    #[test]
    fn arrows_fit_their_grid() {
        let all = vectors(&[[3.0, 4.0, 0.0], [1.0, 0.0, 0.0]], None, None);
        assert!((drawn_scale(&all, None, None, 2.0) - 0.36).abs() < 1e-12);
        assert_eq!(drawn_scale(&all, None, Some(1.0), 2.0), 1.0);
        assert_eq!(drawn_scale(&all, Some(3.0), Some(1.0), 2.0), 3.0);
        assert!((spacing_of(&[vec![0.0, 2.0, 0.0, 2.0], vec![0.0, 0.0, 2.0, 2.0]]) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn hover_numbers_are_short() {
        assert_eq!(short(0.123456), "0.1235");
        assert_eq!(short(-12345.6), "-12350");
    }
}
