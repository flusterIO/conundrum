use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_array::{axis_lengths, spread, steps},
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput, get_bool, get_number},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                
                plotly_plot::{PlotFigure, PlotlyPlot},
                prop_reader::{PlotRange, PropReader},
                xyz_points::surface_axes,
            },
            component_trait::ConundrumComponent,
        },
        runtime::{
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::general::component_constants::{any_component_id::AnyComponentName, component_names::EmbeddableComponentName},
    parsers::conundrum::{logic::object::object::ConundrumObject, rhai::rhai_value_format::format_float},
};

const DEFAULT_SURFACE_SAMPLES: u32 = 50;
const MAX_SURFACE_SAMPLES: u32 = 200;

/// The plot's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct SurfacePlotProps {
    /// `z`: a function of x and y, or rows of heights (`z={[[1, 2], [3, 4]]}`).
    pub z: Option<PlotInput>,
    /// `x` and `y`: the grid's axes for rows of heights. Functions use the ranges below.
    pub x: Option<PlotInput>,
    pub y: Option<PlotInput>,
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    /// Steps across each axis.
    pub samples: u32,
    /// Draw contour lines projected on the floor.
    pub contours: bool,
    /// Show the color scale beside the plot.
    pub colorbar: bool,
    pub opacity: Option<f64>,
    pub dataset: Option<String>,
}

/// ## SurfacePlot
///
/// A surface `z = f(x, y)`, drawn by plotly.js: drag to rotate, scroll to zoom, hover for values.
/// Colored along the theme's color scale (`theme="viridis"`, …).
///
/// The function is called once with every grid point (numpy style), and the result is cached
/// until the function, the ranges or the note's `Logic` blocks change.
///
/// The full user-facing documentation lives in `embedded/component_docs/surface-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <SurfacePlot z={(x, y) => sin(x) * cos(y)} xMin={-3.14} xMax={3.14} yMin={-3.14} yMax={3.14} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SurfacePlot {
    pub common: PlotCommonProps,
    pub props: SurfacePlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl SurfacePlot {
    pub fn is_block_level(&self) -> bool {
        true
    }
}

impl PlotlyPlot for SurfacePlot {
    fn plot_name(&self) -> &'static str {
        "SurfacePlot"
    }

    fn common(&self) -> &PlotCommonProps {
        &self.common
    }

    fn prop_error(&self) -> Option<&str> {
        self.prop_error.as_deref()
    }

    fn data_key(&self) -> String {
        serde_json::to_string(&self.props).unwrap_or_default()
    }

    fn is_3d(&self) -> bool {
        true
    }

    fn build_figure(&self, res: &ArcState) -> Result<PlotFigure, String> {
        let p = &self.props;
        let Some(z_input) = &p.z else {
            return Err("Give the surface `z`, like z={(x, y) => x * y}.".to_string());
        };
        let ctx = PlotContext::new(res, p.dataset.as_deref(), &[("z", z_input)])?;
        let (default_x, default_y) = surface_axes((p.x_min, p.x_max), (p.y_min, p.y_max), p.samples as usize);
        let axis = |key: &str, input: &Option<PlotInput>, default: Vec<f64>| -> Result<Vec<f64>, String> {
            match input {
                Some(i) => ctx.numbers(key, i, &[]),
                None => Ok(default),
            }
        };
        let (x, y) = match z_input {
            PlotInput::Rows(rows) => {
                let cols = rows.first().map(|r| r.len()).unwrap_or(0);
                (axis("x", &p.x, (0..cols).map(|i| i as f64).collect())?,
                 axis("y", &p.y, (0..rows.len()).map(|i| i as f64).collect())?)
            }
            _ => (axis("x", &p.x, default_x)?, axis("y", &p.y, default_y)?),
        };
        let (x, y, z) = match z_input {
            PlotInput::Array(array) => {
                let numbers = array.numbers("z", 2)?;
                let (rows, columns) = (numbers.shape()[0], numbers.shape()[1]);
                let most = MAX_SURFACE_SAMPLES as usize;
                let (drawn_rows, drawn_columns) = (steps(rows, most), steps(columns, most));
                // A list of positions with one for each row or column is thinned with them.
                let place = |given: bool, all: Vec<f64>, range: (f64, f64), length: usize, drawn: &[usize]| match given {
                    true if all.len() == length => drawn.iter().map(|i| all[*i]).collect(),
                    true => all,
                    false => spread(PlotRange { min: range.0, max: range.1 }, length, drawn),
                };
                let z = drawn_rows.iter().map(|row| drawn_columns.iter().map(|column| numbers[[*row, *column]]).collect()).collect();
                (place(p.x.is_some(), x, (p.x_min, p.x_max), columns, &drawn_columns),
                 place(p.y.is_some(), y, (p.y_min, p.y_max), rows, &drawn_rows),
                 z)
            }
            _ => {
                let z = ctx.grid("z", z_input, &x, &y)?;
                (x, y, z)
            }
        };
        let mut trace = json!({
            "type": "surface",
            "x": x,
            "y": y,
            "z": z,
            "showscale": p.colorbar,
        });
        if let Some(opacity) = p.opacity {
            trace["opacity"] = json!(opacity);
        }
        if p.contours {
            trace["contours"] = json!({ "z": { "show": true, "usecolormap": true, "project": { "z": true } } });
        }
        Ok(PlotFigure { traces: vec![trace],
                        layout: json!({ "showlegend": false }) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let p = &self.props;
        match &p.z {
            Some(PlotInput::Function(f)) => format!("[Surface plot: {}z = {} for x from {} to {} and y from {} to {}]",
                                                    title,
                                                    f.source(),
                                                    format_float(p.x_min),
                                                    format_float(p.x_max),
                                                    format_float(p.y_min),
                                                    format_float(p.y_max)),
            Some(other) => format!("[Surface plot: {}{}]", title, other.describe()),
            None => format!("[Surface plot: {}]", title),
        }
    }
}

impl SurfacePlot {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for SurfacePlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for SurfacePlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for SurfacePlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for SurfacePlot {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        if state.targets_html_js() {
            drop(state);
            self.to_html_js_component(res)
        } else if state.is_plain_text() {
            drop(state);
            self.to_plain_text(res)
        } else {
            drop(state);
            self.to_markdown(res)
        }
    }
}

impl ConundrumComponent for SurfacePlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::SurfacePlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 480.0);
        let mut prop_error = None;
        let mut take = |key: &str| match PlotInput::from_props(&props, key)? {
            Ok(i) => Some(i),
            Err(e) => {
                prop_error.get_or_insert(e);
                None
            }
        };
        let (z, x, y) = (take("z"), take("x"), take("y"));
        match &z {
            None => {
                prop_error.get_or_insert("Give the surface `z`, like z={(x, y) => x * y}, or rows of heights.".to_string());
            }
            Some(PlotInput::Function(f)) if f.params.len() != 2 => {
                prop_error.get_or_insert("`z` should take two parameters, like z={(x, y) => x * y}.".to_string());
            }
            Some(PlotInput::Function(_)) | Some(PlotInput::Rows(_)) | Some(PlotInput::Array(_)) => {}
            Some(_) => {
                prop_error.get_or_insert("`z` should be a function of x and y, or rows of heights like z={[[1, 2], [3, 4]]}.".to_string());
            }
        }
        let mut read = PropReader::new(&props);
        let lengths = axis_lengths(&z, 2);
        let [(x_min, x_max), (y_min, y_max)] = [(0, "x"), (1, "y")].map(|(i, axis)| {
                                                   let range = match &lengths {
                                                       Some(lengths) => read.range_of(axis, lengths[i]),
                                                       None => read.range(axis, -5.0, 5.0),
                                                   };
                                                   (range.min, range.max)
                                               });
        if let Some(problem) = read.finish() {
            prop_error.get_or_insert(problem);
        }
        Ok(SurfacePlot { props: SurfacePlotProps { z,
                                                   x,
                                                   y,
                                                   x_min,
                                                   x_max,
                                                   y_min,
                                                   y_max,
                                                   samples: get_number(&props, "samples").map(|n| n.round().max(2.0) as u32)
                                                                                         .unwrap_or(DEFAULT_SURFACE_SAMPLES)
                                                                                         .clamp(2, MAX_SURFACE_SAMPLES),
                                                   contours: get_bool(&props, "contours").unwrap_or(false),
                                                   colorbar: get_bool(&props, "colorbar").unwrap_or(false),
                                                   opacity: get_number(&props, "opacity"),
                                                   dataset: common.dataset.clone() },
                         common,
                         prop_error })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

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
    fn samples_a_grid_in_one_call() {
        let html = render("<SurfacePlot z={(x, y) => x + y} xMin={0} xMax={1} yMin={0} yMax={1} samples={2} />\n");
        assert!(html.contains("&quot;surface&quot;") && html.contains("[[0.0,1.0],[1.0,2.0]]"), "{}", html);
    }

    #[test]
    fn takes_rows_of_heights() {
        let html = render("<SurfacePlot z={[[1, 2], [3, 4]]} />\n");
        assert!(html.contains("[[1.0,2.0],[3.0,4.0]]"), "{}", html);
    }

    #[test]
    fn starts_from_the_camera() {
        let html = render("<SurfacePlot z={[[1, 2], [3, 4]]} camera=\"top\" />\n");
        assert!(html.contains("&quot;camera&quot;") && html.contains("&quot;hideButtons&quot;:false"), "{}", html);
        let html = render("<SurfacePlot z={[[1, 2], [3, 4]]} camera={[45, 30, 1.5]} />\n");
        assert!(html.contains("&quot;camera&quot;") && !html.contains("cdrm-plot-error"), "{}", html);
        for bad in ["{[45]}", "{[45, 30, 0]}", "{[45, 120]}", "\"sideways\""] {
            let html = render(&format!("<SurfacePlot z={{[[1, 2], [3, 4]]}} camera={bad} />\n"));
            assert!(html.contains("cdrm-plot-error") && html.contains("camera={[45, 30]}"), "{bad}: {html}");
        }
    }
}
