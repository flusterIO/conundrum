use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_array::{ArrayGrid, axis_lengths},
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plotly_plot::{PlotFigure, PlotlyPlot},
                prop_reader::{PlotRange, PropReader},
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
    parsers::conundrum::logic::object::object::ConundrumObject,
};

const DEFAULT_SAMPLES: u32 = 20;
const MAX_SAMPLES: u32 = 40;
const DEFAULT_OPACITY: f64 = 0.1;
const DEFAULT_SURFACES: u32 = 17;
const MAX_SURFACES: u32 = 50;
const AXES: [&str; 3] = ["x", "y", "z"];
const EXAMPLE: &str = "value={(x, y, z) => exp(-(x ** 2 + y ** 2 + z ** 2))}";

/// The plot's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct VolumePlotProps {
    /// `value`: a function of x, y and z, or an array or column with matching positions.
    pub value: Option<PlotInput>,
    /// `x`, `y` and `z` for arrays. Empty for a grid.
    pub positions: Vec<PlotInput>,
    pub ranges: Vec<PlotRange>,
    /// Steps along each axis.
    pub samples: u32,
    /// The part of the values that's shown.
    pub value_min: Option<f64>,
    pub value_max: Option<f64>,
    /// The opacity of each layer.
    pub opacity: f64,
    /// How many layers are drawn.
    pub surfaces: u32,
    pub colorbar: bool,
    pub dataset: Option<String>,
}

/// ## VolumePlot
///
/// A quantity through a whole volume, such as a density, drawn by plotly.js as see-through layers: drag
/// to rotate, scroll to zoom, hover for values.
///
/// The full user-facing documentation lives in `embedded/component_docs/volume-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <VolumePlot value={(x, y, z) => exp(-(x ** 2 + y ** 2 + z ** 2))} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VolumePlot {
    pub common: PlotCommonProps,
    pub props: VolumePlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl VolumePlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl PlotlyPlot for VolumePlot {
    fn plot_name(&self) -> &'static str {
        "VolumePlot"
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
        let Some(value) = &p.value else {
            return Err(format!("Give the plot `value`, like {EXAMPLE}."));
        };
        let mut inputs = vec![("value", value)];
        let grid = ArrayGrid::of(&inputs, &p.positions, 3, MAX_SAMPLES)?;
        inputs.extend(AXES.into_iter().zip(&p.positions));
        let ctx = PlotContext::new(res, p.dataset.as_deref(), &inputs)?;
        let at = match &grid {
            Some(grid) => grid.positions(&p.ranges),
            None => ctx.positions(&AXES, &p.positions, &p.ranges, p.samples)?,
        };
        let values = match (&grid, value) {
            (Some(grid), PlotInput::Array(array)) => grid.numbers("value", array)?,
            _ => ctx.numbers_at("value", value, &[("x", &at[0]), ("y", &at[1]), ("z", &at[2])])?,
        };
        let mut trace = json!({
            "type": "volume",
            "x": at[0],
            "y": at[1],
            "z": at[2],
            "value": values,
            "opacity": p.opacity,
            "surface": { "count": p.surfaces },
            "showscale": p.colorbar,
        });
        for (key, limit) in [("isomin", p.value_min), ("isomax", p.value_max)] {
            if let Some(limit) = limit {
                trace[key] = json!(limit);
            }
        }
        Ok(PlotFigure { traces: vec![trace],
                        layout: json!({ "showlegend": false }) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        match &self.props.value {
            Some(value) => format!("[Volume plot: {}value = {}]", title, value.describe()),
            None => format!("[Volume plot: {}]", title),
        }
    }
}

impl HtmlJsComponentResult for VolumePlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for VolumePlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for VolumePlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for VolumePlot {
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

impl ConundrumComponent for VolumePlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::VolumePlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 480.0);
        let mut read = PropReader::new(&props);
        let (value_min, value_max) = (read.number("valueMin"), read.number("valueMax"));
        if let (Some(min), Some(max)) = (value_min, value_max) {
            if max <= min {
                read.fail("`valueMax` must be greater than `valueMin`.");
            }
        }
        let opacity = read.number("opacity").unwrap_or(DEFAULT_OPACITY);
        if !(0.0..=1.0).contains(&opacity) {
            read.fail("`opacity` goes from 0 to 1. Each layer is see-through, so try opacity={0.1}.");
        }
        let value = read.required("value", EXAMPLE);
        let lengths = axis_lengths(&value, 3);
        let ranges = AXES.iter()
                         .enumerate()
                         .map(|(i, axis)| match &lengths {
                             Some(lengths) => read.range_of(axis, lengths[i]),
                             None => read.range(axis, -5.0, 5.0),
                         })
                         .collect();
        let own = VolumePlotProps { value,
                                    positions: read.positions(&AXES),
                                    ranges,
                                    samples: read.samples(DEFAULT_SAMPLES, MAX_SAMPLES),
                                    value_min,
                                    value_max,
                                    opacity,
                                    surfaces: read.number("surfaces")
                                                  .map_or(DEFAULT_SURFACES, |n| n.round().max(1.0) as u32)
                                                  .min(MAX_SURFACES),
                                    colorbar: read.flag("colorbar", true),
                                    dataset: common.dataset.clone() };
        Ok(VolumePlot { props: own,
                        common,
                        prop_error: read.finish() })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{
        lang::runtime::parse_conundrum_string::parse_elements,
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    fn render(content: &str) -> String {
        let mut input = wrap_test_conundrum_content(content);
        let elements = parse_elements(&mut input).unwrap_or_else(|e| panic!("Parses {:?}: {:?}", content, e));
        elements.iter()
                .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                .collect()
    }

    #[test]
    fn samples_a_cube_in_matching_order() {
        let html = render("<VolumePlot value={(x, y, z) => x + 10 * y + 100 * z} xMin={0} xMax={1} yMin={0} yMax={1} zMin={0} zMax={1} samples={2} />\n");
        assert!(html.contains("&quot;x&quot;:[0.0,1.0,0.0,1.0,0.0,1.0,0.0,1.0]"), "{html}");
        assert!(html.contains("&quot;z&quot;:[0.0,0.0,0.0,0.0,1.0,1.0,1.0,1.0]"), "{html}");
        assert!(html.contains("&quot;value&quot;:[0.0,1.0,10.0,11.0,100.0,101.0,110.0,111.0]"), "{html}");
        assert!(html.contains("&quot;opacity&quot;:0.1") && html.contains("&quot;count&quot;:17"), "{html}");
    }

    #[test]
    fn shows_part_of_the_values() {
        let html = render("<VolumePlot value={(x, y, z) => x} samples={2} valueMin={0.2} valueMax={0.8} surfaces={5} opacity={0.3} />\n");
        assert!(html.contains("&quot;isomin&quot;:0.2") && html.contains("&quot;isomax&quot;:0.8"), "{html}");
        assert!(html.contains("&quot;count&quot;:5") && html.contains("&quot;opacity&quot;:0.3"), "{html}");
        assert!(render("<VolumePlot value={(x, y, z) => x} valueMin={1} valueMax={0} />\n").contains("cdrm-plot-error"));
    }

    #[test]
    fn explains_what_does_not_fit() {
        assert!(render("<VolumePlot />\n").contains("Give the plot `value`"));
        assert!(render("<VolumePlot value={(x, y) => x} />\n").contains("3 parameters"));
        let html = render("<VolumePlot x={[1, 2]} y={[1, 2]} z={[1, 2]} value={[1, 2, 3]} />\n");
        assert!(html.contains("3 values") && html.contains("2 points"), "{html}");
    }
}
