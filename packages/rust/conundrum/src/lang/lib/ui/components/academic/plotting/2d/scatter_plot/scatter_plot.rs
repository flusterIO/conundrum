use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput, get_bool, get_number},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plot_terminal::terminal_xy_plot,
                plotly_plot::{PlotFigure, PlotlyPlot},
                xy_series::{XValues, XySeriesData},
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

/// The plot's own properties: its data and how its points are drawn.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct ScatterPlotProps {
    pub data: XySeriesData,
    pub y_min: Option<f64>,
    pub y_max: Option<f64>,
    /// Marker size in pixels.
    pub size: f64,
    /// Colors each point by a value: an array, a column, or a function of x and y. Points are
    /// colored along the theme's color scale.
    pub color_by: Option<PlotInput>,
    /// Connect the points with lines.
    pub lines: bool,
    pub opacity: Option<f64>,
}

/// ## ScatterPlot
///
/// Points from data or functions, drawn by plotly.js with zoom, pan and hover for values.
///
/// It takes the same data properties as [`LinePlot`](crate::lang::lib::ui::components::academic::plotting::two_d::line_plot::line_plot::LinePlot)
/// (`x`, `y` … `y9`, functions, datasets), plus `size`, `colorBy`, `lines` and `opacity`.
///
/// The full user-facing documentation lives in `embedded/component_docs/scatter-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <ScatterPlot data="trials" x="dose" y="response" colorBy="age" />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScatterPlot {
    pub common: PlotCommonProps,
    pub props: ScatterPlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl ScatterPlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    /// The `colorBy` values for one series.
    fn colors(&self, res: &ArcState, x: &XValues, y: &[f64]) -> Result<Option<Vec<f64>>, String> {
        let Some(input) = &self.props.color_by else {
            return Ok(None);
        };
        let ctx = PlotContext::new(res, self.props.data.dataset.as_deref(), &[("colorBy", input)])?;
        if input.as_function().is_some() {
            let XValues::Numbers(x) = x else {
                return Err("`colorBy` is a function of x and y, so `x` needs to hold numbers.".to_string());
            };
            Ok(Some(ctx.numbers("colorBy", input, &[("x", x), ("y", y)])?))
        } else {
            Ok(Some(ctx.numbers("colorBy", input, &[])?))
        }
    }
}

impl PlotlyPlot for ScatterPlot {
    fn plot_name(&self) -> &'static str {
        "ScatterPlot"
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

    fn build_figure(&self, res: &ArcState) -> Result<PlotFigure, String> {
        let p = &self.props;
        let mode = if p.lines { "lines+markers" } else { "markers" };
        let mut traces: Vec<Value> = Vec::new();
        for s in p.data.resolve(res)? {
            let mut marker = json!({ "size": p.size });
            if let Some(opacity) = p.opacity {
                marker["opacity"] = json!(opacity);
            }
            if let Some(colors) = self.colors(res, &s.x, &s.y)? {
                marker["color"] = json!(colors);
                marker["showscale"] = json!(true);
            }
            let mut trace = json!({ "type": "scatter", "mode": mode, "x": s.x.to_json(), "y": s.y, "marker": marker });
            s.add_errors(&mut trace);
            if let Some(label) = s.label {
                trace["name"] = json!(label);
            }
            traces.push(trace);
        }
        let mut layout = json!({});
        if p.y_min.is_some() || p.y_max.is_some() {
            layout["yaxis"] = json!({ "range": [p.y_min, p.y_max] });
        }
        Ok(PlotFigure { traces, layout })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let colored = self.props
                          .color_by
                          .as_ref()
                          .map(|c| format!(", colored by {}", c.describe()))
                          .unwrap_or_default();
        format!("[Scatter plot: {}{}{}]", title, self.props.data.describe(), colored)
    }

    fn to_terminal_plot(&self, res: &ArcState, figure: &PlotFigure) -> Option<ConundrumModalResult<String>> {
        terminal_xy_plot(res, figure, &self.common, None, self.props.y_min, self.props.y_max, !self.props.lines).map(Ok)
    }
}

impl ScatterPlot {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for ScatterPlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for ScatterPlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for ScatterPlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for ScatterPlot {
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

impl ConundrumComponent for ScatterPlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::ScatterPlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 360.0);
        let (data, mut prop_error) = XySeriesData::from_props(&props, common.dataset.clone());
        let color_by = match PlotInput::from_props(&props, "colorBy") {
            Some(Ok(input)) => Some(input),
            Some(Err(e)) => {
                prop_error.get_or_insert(e);
                None
            }
            None => None,
        };
        Ok(ScatterPlot { props: ScatterPlotProps { data,
                                                   y_min: get_number(&props, "yMin"),
                                                   y_max: get_number(&props, "yMax"),
                                                   size: get_number(&props, "size").unwrap_or(8.0),
                                                   color_by,
                                                   lines: get_bool(&props, "lines").unwrap_or(false),
                                                   opacity: get_number(&props, "opacity") },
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
    fn colors_points_by_a_function() {
        let html = render("<ScatterPlot x={[1, 2, 3]} y={[3, 1, 2]} colorBy={(x, y) => x + y} />\n");
        assert!(html.contains("&quot;markers&quot;") && html.contains("[4.0,3.0,5.0]"), "{}", html);
    }

    #[test]
    fn draws_error_bars() {
        let html = render("<ScatterPlot x={[1, 2, 3]} y={[3, 1, 2]} yError={0.5} xError={[0.1, 0.2, 0.3]} />\n");
        assert!(html.contains(r#"&quot;error_y&quot;:{&quot;type&quot;:&quot;constant&quot;,&quot;value&quot;:0.5}"#), "{}", html);
        assert!(html.contains("&quot;error_x&quot;") && html.contains("[0.1,0.2,0.3]"), "{}", html);
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} yError={[1, 2]} yErrorMinus={0.5} />\n");
        assert!(html.contains("&quot;arrayminus&quot;:[0.5,0.5]") && html.contains("&quot;symmetric&quot;:false"), "{}", html);
    }

    #[test]
    fn each_series_has_its_own_error_bars() {
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} y2={[4, 5]} yError2={0.25} />\n");
        assert_eq!(html.matches("&quot;error_y&quot;").count(), 1, "{}", html);
        assert!(html.contains("&quot;value&quot;:0.25"), "{}", html);
    }

    #[test]
    fn explains_error_bars_that_do_not_fit() {
        let html = render("<ScatterPlot x={[1, 2, 3]} y={[3, 1, 2]} yError={[1, 2]} />\n");
        assert!(html.contains("cdrm-plot-error") && html.contains("has 2 values, but there are 3 points"), "{}", html);
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} yError={-1} />\n");
        assert!(html.contains("negative"), "{}", html);
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} yErrorMinus={1} />\n");
        assert!(html.contains("Add `yError`"), "{}", html);
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} yError2={1} />\n");
        assert!(html.contains("add `y2`"), "{}", html);
    }

    #[test]
    fn a_flat_plot_ignores_the_camera() {
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} camera=\"sideways\" hideButtons />\n");
        assert!(!html.contains("cdrm-plot-error") && html.contains("&quot;hideButtons&quot;:true"), "{}", html);
    }

    #[test]
    fn a_blank_error_is_missing() {
        crate::ecosystem::datasets::dataset_registry::register_dataset_csv("blank_errors".to_string(),
                                                                           "x,y,e\n1,2,0.5\n2,3,\n3,4,0.25\n".to_string()).unwrap();
        let html = render("<ScatterPlot data=\"blank_errors\" x=\"x\" y=\"y\" yError=\"e\" />\n");
        assert!(html.contains("&quot;array&quot;:[0.5,null,0.25]"), "{}", html);
        let html = render("<ScatterPlot x={[1, 2]} y={[3, 1]} yError={1} yErrorMinus={-1} />\n");
        assert!(html.contains("`yErrorMinus` has a negative value"), "{}", html);
    }
}
