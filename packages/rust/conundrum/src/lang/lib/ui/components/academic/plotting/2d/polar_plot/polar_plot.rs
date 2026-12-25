use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput, linspace},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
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

const DEFAULT_SAMPLES: u32 = 400;
const MAX_SAMPLES: u32 = 5000;

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct PolarSeries {
    /// The property it came from (`r2`).
    pub key: String,
    pub input: PlotInput,
    pub label: Option<String>,
}

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PolarKind {
    Line,
    Points,
    Area,
    Bars,
}

enum Angles {
    Numbers(Vec<f64>),
    Labels(Vec<String>),
}

/// The plot's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct PolarPlotProps {
    /// `r` … `r9`.
    pub series: Vec<PolarSeries>,
    /// `theta`: the angles for arrays. They can be labels, like compass directions.
    pub theta: Option<PlotInput>,
    pub theta_min: f64,
    pub theta_max: f64,
    pub samples: u32,
    /// Angles are written in degrees.
    pub degrees: bool,
    pub kind: PolarKind,
    pub dataset: Option<String>,
}

/// ## PolarPlot
///
/// Curves, points or bars around a center, drawn by plotly.js: `r` is the distance at each angle `theta`.
/// Angles are in radians, like the functions a note calls, unless `degrees` is set.
///
/// The full user-facing documentation lives in `embedded/component_docs/polar-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <PolarPlot r={(theta) => 1 + cos(theta)} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PolarPlot {
    pub common: PlotCommonProps,
    pub props: PolarPlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl PolarPlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl PlotlyPlot for PolarPlot {
    fn plot_name(&self) -> &'static str {
        "PolarPlot"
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

    fn is_polar(&self) -> bool {
        true
    }

    fn build_figure(&self, res: &ArcState) -> Result<PlotFigure, String> {
        let p = &self.props;
        let mut inputs: Vec<(&str, &PlotInput)> = p.series.iter().map(|s| (s.key.as_str(), &s.input)).collect();
        // A function in `theta` is refused below.
        inputs.extend(p.theta.iter().filter(|input| input.as_function().is_none()).map(|input| ("theta", input)));
        let ctx = PlotContext::new(res, p.dataset.as_deref(), &inputs)?;
        let angles = match &p.theta {
            None if p.series.iter().any(|s| s.input.as_function().is_none()) => {
                return Err("An array of `r` needs its angles. Add `theta`, like theta={[0, 1, 2]}.".to_string());
            }
            None => Angles::Numbers(linspace(p.theta_min, p.theta_max, p.samples as usize)),
            Some(input @ PlotInput::Text(_)) => Angles::Labels(ctx.labels("theta", input)?),
            Some(input) => {
                let numbers = ctx.numbers("theta", input, &[])?;
                // A column of words, like the directions of a wind rose.
                if !numbers.is_empty() && numbers.iter().all(|n| n.is_nan()) {
                    Angles::Labels(ctx.labels("theta", input)?)
                } else {
                    Angles::Numbers(numbers)
                }
            }
        };
        let mut traces: Vec<Value> = Vec::new();
        for s in &p.series {
            let (theta, r) = match &angles {
                Angles::Numbers(theta) => {
                    let r = ctx.numbers_at(&s.key, &s.input, &[("theta", theta)])?;
                    let degrees = theta.iter().map(|t| if p.degrees { *t } else { t.to_degrees() });
                    // A negative distance is the same distance the other way, which draws all the
                    // petals of a rose. Plotly would leave it out.
                    let (theta, r): (Vec<f64>, Vec<f64>) =
                        degrees.zip(r).map(|(t, r)| if r < 0.0 { (t + 180.0, -r) } else { (t, r) }).unzip();
                    (json!(theta), r)
                }
                Angles::Labels(labels) => {
                    if s.input.as_function().is_some() {
                        return Err(format!("`{}` is a function of theta, so `theta` needs to hold numbers.", s.key));
                    }
                    let r = ctx.numbers(&s.key, &s.input, &[])?;
                    if r.len() != labels.len() {
                        return Err(format!("`{}` has {} values, but `theta` has {}.", s.key, r.len(), labels.len()));
                    }
                    (json!(labels), r)
                }
            };
            let mut trace = match p.kind {
                PolarKind::Bars => json!({ "type": "barpolar" }),
                PolarKind::Points => json!({ "type": "scatterpolar", "mode": "markers" }),
                PolarKind::Line => json!({ "type": "scatterpolar", "mode": "lines", "line": { "width": 2 } }),
                PolarKind::Area => json!({ "type": "scatterpolar", "mode": "lines", "line": { "width": 2 }, "fill": "toself" }),
            };
            trace["theta"] = theta;
            trace["r"] = json!(r);
            let label = s.label.clone().or_else(|| match &s.input {
                                           _ if p.series.len() < 2 => None,
                                           PlotInput::Function(f) => Some(f.source()),
                                           PlotInput::Column(name) => Some(name.clone()),
                                           _ => Some(s.key.clone()),
                                       });
            if let Some(label) = label {
                trace["name"] = json!(label);
            }
            traces.push(trace);
        }
        // Directions go around like a compass: the first at the top, then clockwise.
        let layout = match angles {
            Angles::Labels(_) => json!({ "polar": { "angularaxis": { "direction": "clockwise", "rotation": 90 } } }),
            Angles::Numbers(_) => json!({}),
        };
        Ok(PlotFigure { traces, layout })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let series: Vec<String> = self.props.series.iter().map(|s| format!("{} = {}", s.key, s.input.describe())).collect();
        format!("[Polar plot: {}{}]", title, series.join(", "))
    }
}

impl HtmlJsComponentResult for PolarPlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for PolarPlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for PolarPlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for PolarPlot {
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

impl ConundrumComponent for PolarPlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::PolarPlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 420.0);
        let mut read = PropReader::new(&props);
        let mut series = Vec::new();
        for i in 1..=9 {
            let number = if i == 1 { String::new() } else { i.to_string() };
            let key = format!("r{number}");
            if let Some(input) = read.input(&key) {
                series.push(PolarSeries { key,
                                          input,
                                          label: read.text(&format!("label{number}")) });
            }
        }
        if series.is_empty() {
            read.fail("Give the plot `r`, like r={(theta) => 1 + cos(theta)}.");
        }
        let kind = match read.text("kind").map(|kind| kind.trim().to_lowercase()).as_deref() {
            None | Some("line") => PolarKind::Line,
            Some("points") => PolarKind::Points,
            Some("area") => PolarKind::Area,
            Some("bars") => PolarKind::Bars,
            Some(other) => {
                read.fail(format!("`kind` can be \"line\", \"points\", \"area\" or \"bars\", not \"{other}\"."));
                PolarKind::Line
            }
        };
        let degrees = read.flag("degrees", false);
        let turn = if degrees { 360.0 } else { std::f64::consts::TAU };
        let range = read.range("theta", 0.0, turn);
        let own = PolarPlotProps { series,
                                   theta: read.data("theta"),
                                   theta_min: range.min,
                                   theta_max: range.max,
                                   samples: read.samples(DEFAULT_SAMPLES, MAX_SAMPLES),
                                   degrees,
                                   kind,
                                   dataset: common.dataset.clone() };
        Ok(PolarPlot { props: own,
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
    fn angles_are_radians_unless_degrees_is_set() {
        let html = render("<PolarPlot r={[1, 2]} theta={[0, 1.5707963267948966]} />\n");
        assert!(html.contains("&quot;theta&quot;:[0.0,90.0]") && html.contains("&quot;mode&quot;:&quot;lines&quot;"), "{html}");
        let html = render("<PolarPlot r={[1, 2]} theta={[0, 90]} degrees />\n");
        assert!(html.contains("&quot;theta&quot;:[0.0,90.0]"), "{html}");
        assert!(html.contains("&quot;polar&quot;") && !html.contains("&quot;xaxis&quot;") && !html.contains("&quot;yaxis&quot;"), "{html}");
    }

    #[test]
    fn a_negative_distance_goes_the_other_way() {
        let html = render("<PolarPlot r={[-1, 2]} theta={[0, 90]} degrees />\n");
        assert!(html.contains("&quot;theta&quot;:[180.0,90.0]") && html.contains("&quot;r&quot;:[1.0,2.0]"), "{html}");
    }

    #[test]
    fn has_four_kinds() {
        let of = |kind: &str| render(&format!("<PolarPlot r={{[1, 2]}} theta={{[0, 1]}} kind=\"{kind}\" />\n"));
        assert!(of("points").contains("&quot;mode&quot;:&quot;markers&quot;"));
        assert!(of("area").contains("&quot;fill&quot;:&quot;toself&quot;"));
        assert!(of("bars").contains("&quot;type&quot;:&quot;barpolar&quot;"));
        let problem = of("pie");
        assert!(["line", "points", "area", "bars"].iter().all(|kind| problem.contains(kind)) && problem.contains("cdrm-plot-error"), "{problem}");
    }

    #[test]
    fn compares_series() {
        let html = render("<PolarPlot r={(theta) => 1.0} r2={(theta) => cos(theta)} label2=\"rose\" samples={5} />\n");
        assert_eq!(html.matches("&quot;scatterpolar&quot;").count(), 2, "{html}");
        assert!(html.contains("&quot;name&quot;:&quot;rose&quot;"), "{html}");
    }

    #[test]
    fn angles_can_be_directions() {
        let html = render("<PolarPlot r={[3, 5]} theta={[\"N\", \"E\"]} kind=\"bars\" />\n");
        assert!(html.contains("[&quot;N&quot;,&quot;E&quot;]"), "{html}");
        assert!(html.contains("&quot;direction&quot;:&quot;clockwise&quot;"), "North is at the top: {html}");
        assert!(render("<PolarPlot r={[3, 5]} />\n").contains("Add `theta`"));
        assert!(render("<PolarPlot />\n").contains("Give the plot `r`"));
    }
}
