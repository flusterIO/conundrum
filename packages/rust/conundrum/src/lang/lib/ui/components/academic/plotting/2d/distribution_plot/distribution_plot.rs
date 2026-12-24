use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput},
                plot_render::{merge_json, render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plotly_plot::{PlotFigure, PlotlyPlot},
                prop_reader::PropReader,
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

const EXAMPLE: &str = "x={[2.1, 2.4, 3.3, 2.8]}";
const MAX_BINS: u32 = 500;

/// The small plot above the histogram.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DistributionMarginal {
    Violin,
    Box,
    Rug,
}

/// The rows of one group.
struct Group {
    label: String,
    x: Vec<f64>,
    y: Vec<f64>,
}

/// The plot's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct DistributionPlotProps {
    /// `x`: the values, as an array or a column.
    pub x: Option<PlotInput>,
    /// `y`: what the bars add up, in place of counting.
    pub y: Option<PlotInput>,
    /// `groupBy`: a label for each value.
    pub group_by: Option<PlotInput>,
    pub marginal: DistributionMarginal,
    /// About how many bars.
    pub bins: Option<u32>,
    pub dataset: Option<String>,
}

/// ## DistributionPlot
///
/// How values are spread: a histogram, with a violin, box or rug of the same values above it, drawn by
/// plotly.js. `groupBy` compares groups, each in its own color in both parts.
///
/// The full user-facing documentation lives in `embedded/component_docs/distribution-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <DistributionPlot data="tips" x="total_bill" groupBy="sex" />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DistributionPlot {
    pub common: PlotCommonProps,
    pub props: DistributionPlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl DistributionPlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl PlotlyPlot for DistributionPlot {
    fn plot_name(&self) -> &'static str {
        "DistributionPlot"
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
        let Some(x_input) = &p.x else {
            return Err(format!("Give the plot `x`, like {EXAMPLE}."));
        };
        let ctx = PlotContext::new(res, p.dataset.as_deref(), &[])?;
        let x = ctx.numbers("x", x_input, &[])?;
        let y = p.y.as_ref().map(|input| ctx.numbers_at("y", input, &[("x", &x)])).transpose()?;
        let labels = p.group_by.as_ref().map(|input| ctx.labels("groupBy", input)).transpose()?;
        if let Some(labels) = &labels {
            if labels.len() != x.len() {
                return Err(format!("`groupBy` has {} labels, but there are {} values. Give one label for each.", labels.len(), x.len()));
            }
        }
        // Without groups, hovering shows the column's name.
        let name = match x_input {
            PlotInput::Column(column) => column.clone(),
            _ => "x".to_string(),
        };
        let mut groups: Vec<Group> = Vec::new();
        for (i, value) in x.iter().enumerate().filter(|(_, value)| value.is_finite()) {
            let label: &str = match &labels {
                Some(labels) if labels[i].trim().is_empty() => "Blank",
                Some(labels) => labels[i].trim(),
                None => &name,
            };
            let at = groups.iter().position(|group| group.label == label).unwrap_or_else(|| {
                                                                              groups.push(Group { label: label.to_string(),
                                                                                                  x: Vec::new(),
                                                                                                  y: Vec::new() });
                                                                              groups.len() - 1
                                                                          });
            groups[at].x.push(*value);
            groups[at].y.extend(y.as_ref().map(|y| y[i]));
        }
        if groups.is_empty() {
            return Err("`x` has no numbers to plot.".to_string());
        }

        let mut traces: Vec<Value> = Vec::new();
        for (i, group) in groups.iter().enumerate() {
            let mut histogram = json!({
                "type": "histogram",
                "x": group.x,
                "name": group.label,
                "legendgroup": group.label,
                "showlegend": labels.is_some(),
                "opacity": if groups.len() > 1 { 0.6 } else { 1.0 },
                // The same bars for every group, so their heights can be compared.
                "bingroup": "cdrm",
                "cdrmSeries": i,
            });
            if y.is_some() {
                histogram["y"] = json!(group.y);
                histogram["histfunc"] = json!("sum");
            }
            if let Some(bins) = p.bins {
                histogram["nbinsx"] = json!(bins);
            }
            traces.push(histogram);
        }
        for (i, group) in groups.iter().enumerate() {
            let mut marginal = json!({
                "type": if p.marginal == DistributionMarginal::Violin { "violin" } else { "box" },
                "orientation": "h",
                "x": group.x,
                "yaxis": "y2",
                "name": group.label,
                "legendgroup": group.label,
                "showlegend": false,
                "cdrmSeries": i,
            });
            if p.marginal == DistributionMarginal::Rug {
                // A box plot showing only its points, as short lines.
                let clear = "rgba(0, 0, 0, 0)";
                merge_json(&mut marginal,
                           &json!({
                               "boxpoints": "all",
                               "jitter": 0,
                               "pointpos": 0,
                               "hoveron": "points",
                               "fillcolor": clear,
                               "line": { "color": clear },
                               "marker": { "symbol": "line-ns-open" },
                           }));
            }
            traces.push(marginal);
        }
        Ok(PlotFigure { traces,
                        layout: json!({
                            "barmode": "overlay",
                            "bargap": 0.02,
                            "xaxis": { "anchor": "y" },
                            "yaxis": { "domain": [0, 0.74] },
                            "yaxis2": {
                                "domain": [0.76, 1],
                                "anchor": "x",
                                "showticklabels": false,
                                "showgrid": false,
                                "zeroline": false,
                                "showline": false,
                                "ticks": "",
                            },
                        }) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let of = self.props.x.as_ref().map(PlotInput::describe).unwrap_or_default();
        let grouped = self.props.group_by.as_ref().map(|g| format!(", grouped by {}", g.describe())).unwrap_or_default();
        format!("[Distribution plot: {}{}{}]", title, of, grouped)
    }
}

impl HtmlJsComponentResult for DistributionPlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for DistributionPlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for DistributionPlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for DistributionPlot {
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

impl ConundrumComponent for DistributionPlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::DistributionPlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 420.0);
        let mut read = PropReader::new(&props);
        let x = read.data("x");
        if x.is_none() {
            read.fail(format!("Give the plot `x`, like {EXAMPLE}, or the name of a dataset column."));
        }
        let marginal = match read.text("marginal").map(|name| name.trim().to_lowercase()).as_deref() {
            None | Some("violin") => DistributionMarginal::Violin,
            Some("box") => DistributionMarginal::Box,
            Some("rug") => DistributionMarginal::Rug,
            Some(other) => {
                read.fail(format!("`marginal` can be \"violin\", \"box\" or \"rug\", not \"{other}\"."));
                DistributionMarginal::Violin
            }
        };
        let own = DistributionPlotProps { x,
                                          y: read.data("y"),
                                          group_by: read.data("groupBy"),
                                          marginal,
                                          bins: read.number("bins").map(|n| (n.round().max(1.0) as u32).min(MAX_BINS)),
                                          dataset: common.dataset.clone() };
        Ok(DistributionPlot { props: own,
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
    fn draws_a_histogram_under_a_violin() {
        let html = render("<DistributionPlot x={[1, 2, 2, 3]} />\n");
        assert_eq!(html.matches("&quot;type&quot;:&quot;histogram&quot;").count(), 1, "{html}");
        assert_eq!(html.matches("&quot;type&quot;:&quot;violin&quot;").count(), 1, "{html}");
        assert!(html.contains("&quot;domain&quot;:[0,0.74]") && html.contains("&quot;domain&quot;:[0.76,1]"), "{html}");
        assert_eq!(html.matches("&quot;showlegend&quot;:false").count(), 2, "One group needs no legend: {html}");
    }

    #[test]
    fn the_small_plot_can_be_a_box_or_a_rug() {
        let html = render("<DistributionPlot x={[1, 2, 2, 3]} marginal=\"box\" />\n");
        assert!(html.contains("&quot;type&quot;:&quot;box&quot;") && !html.contains("line-ns-open"), "{html}");
        let html = render("<DistributionPlot x={[1, 2, 2, 3]} marginal=\"rug\" />\n");
        assert!(html.contains("&quot;type&quot;:&quot;box&quot;") && html.contains("line-ns-open"), "{html}");
        let html = render("<DistributionPlot x={[1, 2]} marginal=\"dots\" />\n");
        assert!(html.contains("cdrm-plot-error") && ["violin", "box", "rug"].iter().all(|name| html.contains(name)), "{html}");
    }

    #[test]
    fn groups_share_a_color_in_both_parts() {
        let html = render("<DistributionPlot x={[1, 2, 3, 4]} groupBy={[\"b\", \"a\", \"b\", \"a\"]} />\n");
        assert_eq!(html.matches("&quot;legendgroup&quot;:&quot;b&quot;").count(), 2, "{html}");
        assert_eq!(html.matches("&quot;cdrmSeries&quot;:0").count(), 2, "{html}");
        assert_eq!(html.matches("&quot;cdrmSeries&quot;:1").count(), 2, "{html}");
        assert_eq!(html.matches("&quot;opacity&quot;:0.6").count(), 2, "{html}");
        assert!(html.contains("&quot;barmode&quot;:&quot;overlay&quot;") && html.contains("[1.0,3.0]"), "{html}");
    }

    #[test]
    fn adds_up_y_and_sets_the_bins() {
        let html = render("<DistributionPlot x={[1, 2]} y={[10, 20]} bins={12} />\n");
        assert!(html.contains("&quot;histfunc&quot;:&quot;sum&quot;") && html.contains("&quot;nbinsx&quot;:12"), "{html}");
    }

    #[test]
    fn explains_what_does_not_fit() {
        let html = render("<DistributionPlot x={[1, 2, 3]} groupBy={[\"a\", \"b\"]} />\n");
        assert!(html.contains("2 labels") && html.contains("3 values"), "{html}");
        assert!(render("<DistributionPlot x={(t) => t} />\n").contains("should be an array"));
        assert!(render("<DistributionPlot />\n").contains("Give the plot `x`"));
    }
}
