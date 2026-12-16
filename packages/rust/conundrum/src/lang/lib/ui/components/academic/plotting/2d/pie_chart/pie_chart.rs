use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput, get_bool, get_number},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plot_terminal::terminal_pie,
                plotly_plot::{PlotFigure, PlotlyPlot},
                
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

/// The chart's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct PieChartProps {
    /// `labels` (or `x`): the slice names, as an array or a dataset column.
    pub labels: Option<PlotInput>,
    /// `values` (or `y`): the slice sizes, as an array or a dataset column.
    pub values: Option<PlotInput>,
    /// The size of the hole in the middle, from 0 to 0.9. `donut` alone is 0.5.
    pub hole: f64,
    pub dataset: Option<String>,
}

/// ## PieChart
///
/// Shares of a whole, drawn by plotly.js with hover for values and percentages. Clicking a
/// legend entry hides its slice.
///
/// The full user-facing documentation lives in `embedded/component_docs/pie-chart-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <PieChart labels={["Rent", "Food", "Other"]} values={[1200, 450, 300]} donut />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PieChart {
    pub common: PlotCommonProps,
    pub props: PieChartProps,
    /// A problem with the properties, shown instead of the chart.
    pub prop_error: Option<String>,
}

impl PieChart {
    pub fn is_block_level(&self) -> bool {
        true
    }
}

impl PlotlyPlot for PieChart {
    fn plot_name(&self) -> &'static str {
        "PieChart"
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
        let (Some(label_input), Some(value_input)) = (&p.labels, &p.values) else {
            return Err("A pie chart needs `labels` and `values`.".to_string());
        };
        let ctx = PlotContext::new(res, p.dataset.as_deref(), &[])?;
        let labels = ctx.labels("labels", label_input)?;
        let values = ctx.numbers("values", value_input, &[])?;
        if labels.len() != values.len() {
            return Err(format!("There are {} labels and {} values. Give each slice one of each.", labels.len(), values.len()));
        }
        let trace = json!({
            "type": "pie",
            "labels": labels,
            "values": values,
            "hole": p.hole,
            "sort": false,
            "textinfo": "percent",
            "hoverinfo": "label+value+percent",
        });
        Ok(PlotFigure { traces: vec![trace],
                        layout: json!({ "showlegend": true }) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let part = |input: &Option<PlotInput>| input.as_ref().map(|i| i.describe()).unwrap_or_default();
        format!("[Pie chart: {}{} of {}]", title, part(&self.props.values), part(&self.props.labels))
    }

    fn to_terminal_plot(&self, res: &ArcState, figure: &PlotFigure) -> Option<ConundrumModalResult<String>> {
        let trace = figure.traces.first()?;
        let labels: Vec<String> =
            trace.get("labels")?.as_array()?.iter().map(|v| v.as_str().unwrap_or_default().to_string()).collect();
        let values: Vec<f64> = trace.get("values")?.as_array()?.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
        Some(Ok(terminal_pie(res, &labels, &values, self.props.hole, &self.common)))
    }
}

impl PieChart {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for PieChart {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for PieChart {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for PieChart {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for PieChart {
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

impl ConundrumComponent for PieChart {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::PieChart)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 360.0);
        let mut prop_error = None;
        let mut take = |keys: &[&str]| {
            keys.iter().find_map(|k| match PlotInput::from_props(&props, k)? {
                                     Ok(i) => Some(i),
                                     Err(e) => {
                                         prop_error.get_or_insert(e);
                                         None
                                     }
                                 })
        };
        let labels = take(&["labels", "x"]);
        let values = take(&["values", "y"]);
        if (labels.is_none() || values.is_none()) && prop_error.is_none() {
            prop_error = Some("A pie chart needs `labels` and `values`, like labels={[\"a\", \"b\"]} values={[3, 1]}.".to_string());
        }
        if matches!(values, Some(PlotInput::Function(_))) || matches!(labels, Some(PlotInput::Function(_))) {
            prop_error.get_or_insert("A pie chart's `labels` and `values` should be arrays or columns.".to_string());
        }
        let hole = get_number(&props, "donut").or_else(|| get_bool(&props, "donut").map(|d| if d { 0.5 } else { 0.0 }))
                                              .unwrap_or(0.0)
                                              .clamp(0.0, 0.9);
        Ok(PieChart { props: PieChartProps { labels,
                                             values,
                                             hole,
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
    fn draws_slices() {
        let html = render("<PieChart labels={[\"a\", \"b\"]} values={[2, 5]} donut />\n");
        assert!(html.contains("&quot;pie&quot;") && html.contains("&quot;hole&quot;:0.5"), "{}", html);
    }

    #[test]
    fn needs_matching_labels_and_values() {
        let html = render("<PieChart labels={[\"a\"]} values={[2, 5]} />\n");
        assert!(html.contains("cdrm-plot-error"), "{}", html);
    }
}
