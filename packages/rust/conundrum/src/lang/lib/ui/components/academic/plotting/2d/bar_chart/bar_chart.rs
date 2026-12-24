use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::get_bool,
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plot_terminal::text_bars,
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

/// The chart's own properties: its data and how its bars are laid out.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct BarChartProps {
    pub data: XySeriesData,
    /// Bars run left to right, with the labels down the side.
    pub horizontal: bool,
    /// Series stack on each other instead of standing side by side.
    pub stacked: bool,
}

/// ## BarChart
///
/// Bars for labeled values, drawn by plotly.js with hover for values.
///
/// It takes the same data properties as `LinePlot`, usually written with their aliases:
/// `labels` (or `x`) for the categories and `values` (or `y`), `values2` … `values9` for the
/// series. Values can be arrays, dataset columns, or functions of numeric x.
///
/// The full user-facing documentation lives in `embedded/component_docs/bar-chart-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <BarChart labels={["Mon", "Tue", "Wed"]} values={[4, 7, 3]} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BarChart {
    pub common: PlotCommonProps,
    pub props: BarChartProps,
    /// A problem with the properties, shown instead of the chart.
    pub prop_error: Option<String>,
}

impl BarChart {
    pub fn is_block_level(&self) -> bool {
        true
    }
}

impl PlotlyPlot for BarChart {
    fn plot_name(&self) -> &'static str {
        "BarChart"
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
        let series = p.data.resolve(res)?;
        // Plotly would read labels like "2022" as numbers, and put them on a number line.
        let numeric_labels = series.iter().any(|s| match &s.x {
                                              XValues::Labels(l) => l.iter().all(|l| l.trim().parse::<f64>().is_ok()),
                                              XValues::Numbers(_) => false,
                                          });
        let traces: Vec<Value> = series.into_iter()
                                  .map(|s| {
                                      let mut trace = if p.horizontal {
                                          json!({ "type": "bar", "orientation": "h", "y": s.x.to_json(), "x": s.y })
                                      } else {
                                          json!({ "type": "bar", "x": s.x.to_json(), "y": s.y })
                                      };
                                      // Error bars follow the values, whichever way the bars point.
                                      if let Some(error) = s.y_error {
                                          trace[if p.horizontal { "error_x" } else { "error_y" }] = error;
                                      }
                                      if let Some(label) = s.label {
                                          trace["name"] = json!(label);
                                      }
                                      trace
                                  })
                                  .collect();
        let category = if p.horizontal { "yaxis" } else { "xaxis" };
        let mut layout = json!({ "barmode": if p.stacked { "stack" } else { "group" }, "bargap": 0.2 });
        layout[category] = json!({ "showgrid": false });
        if numeric_labels {
            layout[category]["type"] = json!("category");
        }
        Ok(PlotFigure { traces, layout })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        format!("[Bar chart: {}{}]", title, self.props.data.describe())
    }

    fn to_terminal_plot(&self, _res: &ArcState, figure: &PlotFigure) -> Option<ConundrumModalResult<String>> {
        let (label_key, value_key) = if self.props.horizontal { ("y", "x") } else { ("x", "y") };
        let labels: Vec<String> = figure.traces
                                        .first()?
                                        .get(label_key)?
                                        .as_array()?
                                        .iter()
                                        .map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()))
                                        .collect();
        let series: Vec<(Option<String>, Vec<f64>)> =
            figure.traces
                  .iter()
                  .map(|t| {
                      (t.get("name").and_then(|n| n.as_str()).map(str::to_string),
                       t.get(value_key)
                        .and_then(|v| v.as_array())
                        .map(|v| v.iter().map(|n| n.as_f64().unwrap_or(f64::NAN)).collect())
                        .unwrap_or_default())
                  })
                  .collect();
        Some(Ok(text_bars(&labels, &series)))
    }
}

impl BarChart {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for BarChart {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for BarChart {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for BarChart {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for BarChart {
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

impl ConundrumComponent for BarChart {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::BarChart)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 360.0);
        let (data, mut prop_error) = XySeriesData::from_props(&props, common.dataset.clone());
        if data.series.iter().any(|s| s.x_error.is_some()) {
            prop_error.get_or_insert("A bar chart's error bars follow its values, so use `yError` in place of `xError`.".to_string());
        }
        Ok(BarChart { props: BarChartProps { data,
                                             horizontal: get_bool(&props, "horizontal").unwrap_or(false),
                                             stacked: get_bool(&props, "stacked").unwrap_or(false) },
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
    fn draws_labeled_bars() {
        let html = render("<BarChart labels={[\"a\", \"b\"]} values={[2, 5]} stacked />\n");
        assert!(html.contains("&quot;bar&quot;") && html.contains("&quot;stack&quot;") && html.contains("&quot;a&quot;"), "{}", html);
    }

    #[test]
    fn labels_that_look_like_numbers_stay_labels() {
        let html = render("<BarChart labels={[\"2022\", \"2023\"]} values={[12, 15]} label=\"Lab\" values2={[5, 9]} label2=\"Field\" stacked />\n");
        assert!(!html.contains("cdrm-plot-error"), "{}", html);
        assert!(html.contains("[&quot;2022&quot;,&quot;2023&quot;]"), "{}", html);
        assert!(html.contains("&quot;type&quot;:&quot;category&quot;"), "{}", html);
        let html = render("<BarChart labels={[2022, 2023]} values={[12, 15]} />\n");
        assert!(html.contains("[2022.0,2023.0]") && !html.contains("&quot;category&quot;"), "{}", html);
    }

    #[test]
    fn error_bars_follow_the_values() {
        let html = render("<BarChart labels={[\"a\", \"b\"]} values={[3, 1]} yError={0.5} horizontal />\n");
        assert!(html.contains("&quot;error_x&quot;") && !html.contains("&quot;error_y&quot;"), "{}", html);
        let html = render("<BarChart labels={[\"a\", \"b\"]} values={[3, 1]} xError={0.5} />\n");
        assert!(html.contains("use `yError`"), "{}", html);
    }
}
