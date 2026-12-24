use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{get_bool, get_number},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plot_terminal::terminal_xy_plot,
                plotly_plot::{PlotFigure, PlotlyPlot},
                xy_series::XySeriesData,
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

/// The plot's own properties: its data and how its lines are drawn.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct LinePlotProps {
    pub data: XySeriesData,
    pub y_min: Option<f64>,
    pub y_max: Option<f64>,
    /// Fill the area under each line.
    pub area: bool,
    /// Mark each point.
    pub markers: bool,
    /// Smooth the lines.
    pub spline: bool,
}

/// ## LinePlot
///
/// Lines through data or functions, drawn by plotly.js: zoom, pan and hover for values. `Plot`
/// is the same component.
///
/// Functions run in the note's Rhai runtime, so they can call anything defined in a `Logic` block,
/// and they're called once with the whole array of x values (numpy style). Results are cached
/// until the functions, data or `Logic` blocks change.
///
/// The full user-facing documentation lives in `embedded/component_docs/line-plot-full.mdx`.
///
/// ### Properties
///
/// - Data: `y` (or `fn`), `y2` … `y9`, `label` … `label9`, `x`, `xt`/`yt`, `xMin`/`xMax`,
///   `tMin`/`tMax`, `samples` (see [`XySeriesData`]), and `data` for a dataset.
/// - `yMin`/`yMax`, `area`, `markers`, `spline`.
/// - Everything in [`PlotCommonProps`]: `id`, `caption`, `title`, axis labels, `height`, themes,
///   and the axis scale (`equalAxes`, `yScale`).
///
/// ### Example
///
/// ```tsx
/// <LinePlot y={(x) => sin(x)} label="sin" y2={(x) => cos(x)} label2="cos" xMin={-6.28} xMax={6.28} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LinePlot {
    pub common: PlotCommonProps,
    pub props: LinePlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl LinePlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    /// Whether the x axis is the function range rather than given data.
    fn function_range(&self) -> Option<(f64, f64)> {
        let d = &self.props.data;
        (d.x.is_none() && d.series.iter().any(|s| s.input.as_function().is_some())).then_some((d.x_min, d.x_max))
    }
}

impl PlotlyPlot for LinePlot {
    fn plot_name(&self) -> &'static str {
        "LinePlot"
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
        let mode = if p.markers { "lines+markers" } else { "lines" };
        let traces: Vec<Value> = p.data
                                  .resolve(res)?
                                  .into_iter()
                                  .map(|s| {
                                      let mut trace = json!({
                                          "type": "scatter",
                                          "mode": mode,
                                          "x": s.x.to_json(),
                                          "y": s.y,
                                          "line": { "width": 2, "shape": if p.spline { "spline" } else { "linear" } },
                                      });
                                      s.add_errors(&mut trace);
                                      if let Some(label) = s.label {
                                          trace["name"] = json!(label);
                                      }
                                      if p.area {
                                          trace["fill"] = json!("tozeroy");
                                      }
                                      trace
                                  })
                                  .collect();
        let mut layout = json!({});
        if let Some((min, max)) = self.function_range() {
            layout["xaxis"] = json!({ "range": [min, max] });
        }
        if p.y_min.is_some() || p.y_max.is_some() {
            layout["yaxis"] = json!({ "range": [p.y_min, p.y_max] });
        }
        Ok(PlotFigure { traces, layout })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        format!("[Line plot: {}{}]", title, self.props.data.describe())
    }

    fn to_terminal_plot(&self, res: &ArcState, figure: &PlotFigure) -> Option<ConundrumModalResult<String>> {
        terminal_xy_plot(res,
                         figure,
                         &self.common,
                         self.function_range(),
                         self.props.y_min,
                         self.props.y_max,
                         false).map(Ok)
    }
}

impl LinePlot {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for LinePlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for LinePlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for LinePlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for LinePlot {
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

impl ConundrumComponent for LinePlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::LinePlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 360.0);
        let (data, prop_error) = XySeriesData::from_props(&props, common.dataset.clone());
        Ok(LinePlot { props: LinePlotProps { data,
                                             y_min: get_number(&props, "yMin"),
                                             y_max: get_number(&props, "yMax"),
                                             area: get_bool(&props, "area").unwrap_or(false),
                                             markers: get_bool(&props, "markers").unwrap_or(false),
                                             spline: get_bool(&props, "spline").unwrap_or(false) },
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
    fn plot_errors_are_reported_as_warnings() {
        let mut input = wrap_test_conundrum_content("<LinePlot y={(x) => undefined_fn(x)} />\n");
        let elements = parse_elements(&mut input).expect("Parses");
        for e in &elements {
            e.to_html_js_component(Arc::clone(&input.state)).expect("Renders");
            e.to_html_js_component(Arc::clone(&input.state)).expect("Renders twice");
        }
        let warnings = input.state.read_arc().data.warnings.clone();
        assert_eq!(warnings.len(), 1, "Reported once: {:?}", warnings);
        assert_eq!(warnings[0].msg, "LinePlot");
        assert!(warnings[0].details.as_deref().unwrap_or("").contains("undefined_fn"), "{:?}", warnings);
    }

    #[test]
    fn renders_a_function_as_a_plotly_spec() {
        let html = render("<LinePlot y={(x) => x * x} xMin={-2} xMax={2} samples={5} />\n");
        assert!(html.contains("data-cdrm-plot") && html.contains("&quot;scatter&quot;"), "{}", html);
        assert!(html.contains("[4.0,1.0,0.0,1.0,4.0]") || html.contains("[4,1,0,1,4]"), "{}", html);
        assert!(!html.contains("figcaption"), "Plain by default: {}", html);
    }

    #[test]
    fn title_and_caption_are_conundrum() {
        let html = render("<LinePlot title=\"Decay *rate* $\\lambda$\" caption=\"An *italic* note with $x^2$.\" y={[1, 2, 4]} />\n");
        let title = html.split("cdrm-plot-title").nth(1).expect("Has a title").split("cdrm-plot-canvas").next().unwrap();
        assert!(title.contains("<span class=\"italic\">rate</span>") && title.contains("katex"), "{}", title);
        let caption = html.split("<figcaption").nth(1).expect("Has a caption");
        assert!(caption.contains("<span class=\"italic\">italic</span>") && caption.contains("katex"), "{}", caption);
        // Plotly can't draw compiled Conundrum, so it isn't given the title.
        assert!(!html.contains("&quot;title&quot;:{&quot;text&quot;"), "{}", html);
    }

    #[test]
    fn plot_is_an_alias() {
        let html = render("<Plot fn={(x) => x} />\n");
        assert!(html.contains("data-cdrm-plot"), "{}", html);
    }

    #[test]
    fn numbered_figures_get_a_caption() {
        let html = render("<LinePlot id=\"growth\" caption=\"Growth.\" y={[1, 2, 4]} />\n");
        assert!(html.contains("id=\"fig-growth\"") && html.contains("Figure 1."), "{}", html);
    }

    #[test]
    fn parses_props_across_lines() {
        let html = render(
            "<LinePlot\n    id=\"cubic\"\n    caption=\"The cubic f(x) = x³ − 2x.\"\n    y={(x) => x * x} label=\"f(x)\"\n    y2={(x) => 2 * x} label2=\"f′(x)\"\n    xMin={-2} xMax={2}\n/>\n",
        );
        assert!(html.contains("data-cdrm-plot") && !html.contains("<lineplot"), "{}", html);
        assert!(html.contains("f′(x)"), "{}", html);
    }

    #[test]
    fn equal_axes_tie_y_to_x() {
        let html = render("<LinePlot xt={(t) => cos(t)} yt={(t) => sin(t)} tMax={6.3} equalAxes />\n");
        assert!(html.contains("&quot;scaleanchor&quot;:&quot;x&quot;"), "{}", html);
        let plain = render("<LinePlot y={(x) => x} />\n");
        assert!(!plain.contains("scaleanchor"), "{}", plain);
    }

    #[test]
    fn reports_bad_functions() {
        let html = render("<LinePlot y={(x, y) => x} />\n");
        assert!(html.contains("cdrm-plot-error"), "{}", html);
    }

    /// `values` as JSON in the rendered spec, written either as floats or as integers.
    fn has_values(html: &str, values: &[f64]) -> bool {
        let floats = values.iter().map(|v| format!("{:?}", v)).collect::<Vec<_>>().join(",");
        let ints = values.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(",");
        html.contains(&format!("[{}]", floats)) || html.contains(&format!("[{}]", ints))
    }

    fn assert_plotted(html: &str) {
        assert!(html.contains("data-cdrm-plot"), "Renders a plot: {}", html);
        assert!(!html.contains("<lineplot"), "Isn't left as raw HTML: {}", html);
        assert!(!html.contains("cdrm-plot-error"), "Has no error: {}", html);
    }

    #[test]
    fn plots_logic_variables() {
        let html = render("<Logic>\nlet xs = [1.0, 2.0, 3.0];\n</Logic>\n\n<LinePlot x={xs} y={xs.map(|v| v * v)} />\n");
        assert_plotted(&html);
        assert!(has_values(&html, &[1.0, 2.0, 3.0]), "x: {}", html);
        assert!(has_values(&html, &[1.0, 4.0, 9.0]), "y: {}", html);
    }

    #[test]
    fn mixes_an_expression_x_with_a_function_y() {
        let html = render("<Logic>\nlet xs = linspace(0.0, 2.0, 3);\n</Logic>\n\n<LinePlot x={xs} y={(x) => x * 10.0} />\n");
        assert_plotted(&html);
        assert!(has_values(&html, &[0.0, 1.0, 2.0]), "x: {}", html);
        assert!(has_values(&html, &[0.0, 10.0, 20.0]), "y: {}", html);
    }

    #[test]
    fn number_properties_take_expressions() {
        let html = render("<Logic>\nlet top = 1.0;\n</Logic>\n\n<LinePlot y={(x) => x} xMin={0} xMax={top * 2.0} samples={3} />\n");
        assert_plotted(&html);
        assert!(has_values(&html, &[0.0, 1.0, 2.0]), "{}", html);
    }

    #[test]
    fn expressions_work_across_lines_and_with_other_properties() {
        let html = render("<Logic>\nlet xs = [1.0, 2.0];\n</Logic>\n\n<LinePlot\n    x={xs}\n    y={\n        xs.map(|v| v + 1.0)\n    }\n    label=\"shifted\"\n    markers\n/>\n");
        assert_plotted(&html);
        assert!(has_values(&html, &[2.0, 3.0]), "{}", html);
        assert!(html.contains("shifted"), "{}", html);
    }

    #[test]
    fn a_bad_expression_shows_an_error_instead_of_raw_html() {
        for content in ["<LinePlot x={missing_variable} y={[1, 2]} />\n",
                        "<LinePlot x={1 +} y={[1, 2]} />\n",
                        "<LinePlot x={#{a: 1}} y={[1, 2]} />\n"]
        {
            let html = render(content);
            assert!(!html.contains("<lineplot"), "{:?} isn't left as raw HTML: {}", content, html);
            assert!(html.contains("cdrm-plot-error"), "{:?} shows an error: {}", content, html);
        }
    }

    #[test]
    fn variables_from_a_later_logic_block_are_not_seen() {
        let html = render("<LinePlot x={later} y={[1, 2]} />\n\n<Logic>\nlet later = [1.0, 2.0];\n</Logic>\n");
        assert!(html.contains("cdrm-plot-error"), "{}", html);
    }

    #[test]
    fn renders_the_reported_note_with_float_arguments() {
        let html = render(
            "<Logic>\nlet v = sym(\"v\");\nlet c = sym(\"c\");\nlet gamma = 1 / sqrt(1 - v**2 / c**2);\nlet f_gamma = lambdify(gamma.subs(#{ \"c\": Const::c }));\nlet x = linspace(0.0, Const::c, 50);\ngamma\n</Logic>\n\n<LinePlot x={x} y={(x) => {\n    linspace(0.0, 10.0, 50)\n}} markers />\n",
        );
        assert_plotted(&html);
    }

    #[test]
    fn renders_the_reported_note_exactly() {
        // Exactly as written in the note: `linspace(0, 10, 50)` with integer arguments.
        let html = render(
            "<Logic>\nlet v = sym(\"v\");\nlet c = sym(\"c\");\nlet gamma = 1 / sqrt(1 - v**2 / c**2);\nlet f_gamma = lambdify(gamma.subs(#{ \"c\": Const::c }));\nlet x = linspace(0.0, Const::c, 50);\ngamma\n</Logic>\n\n<LinePlot x={x} y={(x) => {\n    linspace(0, 10, 50)\n}} markers />\n",
        );
        assert_plotted(&html);
    }
}

