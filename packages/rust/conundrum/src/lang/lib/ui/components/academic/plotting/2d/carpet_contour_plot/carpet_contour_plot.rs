use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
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
const MAX_SAMPLES: u32 = 100;
const PARAMETERS: [&str; 2] = ["a", "b"];
/// Ties the contours to their grid. It only has to be unique within one plot.
const CARPET: &str = "carpet";
const EXAMPLE_Y: &str = "y={(a, b) => a * sin(b)}";
const EXAMPLE_Z: &str = "z={(a, b) => a ** 2}";
const CONTOUR_KEYS: [&str; 3] = ["contourStart", "contourEnd", "contourSize"];

/// 1, 2 or 5 times a power of ten, for about five lines across the values.
fn tick_step(values: &[f64]) -> f64 {
    let finite = || values.iter().copied().filter(|n| n.is_finite());
    let rough = (finite().fold(f64::NEG_INFINITY, f64::max) - finite().fold(f64::INFINITY, f64::min)) / 5.0;
    if !rough.is_finite() || rough <= 0.0 {
        return 1.0;
    }
    let power = 10f64.powf(rough.log10().floor());
    power * match rough / power {
        r if r < 1.5 => 1.0,
        r if r < 3.5 => 2.0,
        r if r < 7.5 => 5.0,
        _ => 10.0,
    }
}

/// The plot's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct CarpetContourPlotProps {
    /// `z`: the height at each point of the grid.
    pub z: Option<PlotInput>,
    /// `x`: where each point is. Without it, Plotly spreads the grid out itself.
    pub x: Option<PlotInput>,
    pub y: Option<PlotInput>,
    /// `a` and `b` for arrays. Empty for a grid.
    pub positions: Vec<PlotInput>,
    pub ranges: Vec<PlotRange>,
    /// Steps along each of a and b.
    pub samples: u32,
    pub contour_start: Option<f64>,
    pub contour_end: Option<f64>,
    pub contour_size: Option<f64>,
    /// Colors the space between contours, not only the lines.
    pub fill: bool,
    /// Draws the curved grid's own lines.
    pub show_grid: bool,
    pub a_label: Option<String>,
    pub b_label: Option<String>,
    pub colorbar: bool,
    pub dataset: Option<String>,
}

/// ## CarpetContourPlot
///
/// Contours over a curved grid, drawn by plotly.js: `x` and `y` say where each point of the grid `(a, b)`
/// is, and `z` is its height. Useful for polar and other curved coordinates, and for airfoils.
///
/// The full user-facing documentation lives in `embedded/component_docs/carpet-contour-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <CarpetContourPlot x={(a, b) => a * cos(b)} y={(a, b) => a * sin(b)} z={(a, b) => a ** 2} aMin={1} aMax={3} bMax={3.14} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CarpetContourPlot {
    pub common: PlotCommonProps,
    pub props: CarpetContourPlotProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl CarpetContourPlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl PlotlyPlot for CarpetContourPlot {
    fn plot_name(&self) -> &'static str {
        "CarpetContourPlot"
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
        let (Some(y), Some(z)) = (&p.y, &p.z) else {
            return Err(format!("Give the plot `y` and `z`, like {EXAMPLE_Y} {EXAMPLE_Z}."));
        };
        let mut inputs: Vec<(&str, &PlotInput)> = vec![("y", y), ("z", z)];
        inputs.extend(p.x.iter().map(|x| ("x", x)));
        let ctx = PlotContext::new(res, p.dataset.as_deref(), &inputs)?;
        let at = ctx.positions(&PARAMETERS, &p.positions, &p.ranges, p.samples)?;
        let args: [(&str, &[f64]); 2] = [("a", &at[0]), ("b", &at[1])];
        let axis = |label: &Option<String>, values: &[f64]| {
            let mut axis = json!({
                "showgrid": p.show_grid,
                "title": { "text": label.clone().unwrap_or_default() },
                // Otherwise there's a line and a label at every step.
                "tickmode": "linear",
                "tick0": 0,
                "dtick": tick_step(values),
            });
            if !p.show_grid {
                axis["showticklabels"] = json!("none");
            }
            axis
        };
        let mut carpet = json!({
            "type": "carpet",
            "carpet": CARPET,
            "a": at[0],
            "b": at[1],
            "y": ctx.numbers_at("y", y, &args)?,
            "aaxis": axis(&p.a_label, &at[0]),
            "baxis": axis(&p.b_label, &at[1]),
        });
        let mut layout = json!({ "showlegend": false });
        match &p.x {
            Some(x) => carpet["x"] = json!(ctx.numbers_at("x", x, &args)?),
            // Plotly made these positions up, so numbers along x would mean nothing.
            None => layout["xaxis"] = json!({ "visible": false }),
        }
        let mut contours = json!({ "coloring": if p.fill { "fill" } else { "lines" } });
        let mut trace = json!({
            "type": "contourcarpet",
            "carpet": CARPET,
            "a": at[0],
            "b": at[1],
            "z": ctx.numbers_at("z", z, &args)?,
            "showscale": p.colorbar,
            // Lines alone have to stand out from the grid.
            "line": { "width": if p.fill { 0.5 } else { 2.5 } },
        });
        if let (Some(start), Some(end), Some(size)) = (p.contour_start, p.contour_end, p.contour_size) {
            contours["start"] = json!(start);
            contours["end"] = json!(end);
            contours["size"] = json!(size);
            trace["autocontour"] = json!(false);
        }
        trace["contours"] = contours;
        Ok(PlotFigure { traces: vec![carpet, trace],
                        layout })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let part = |key: &str, input: &Option<PlotInput>| input.as_ref().map(|i| format!("{key} = {}", i.describe()));
        let parts: Vec<String> =
            [part("z", &self.props.z), part("x", &self.props.x), part("y", &self.props.y)].into_iter().flatten().collect();
        format!("[Contours over a curved grid: {}{}]", title, parts.join(", "))
    }
}

impl HtmlJsComponentResult for CarpetContourPlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for CarpetContourPlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for CarpetContourPlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for CarpetContourPlot {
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

impl ConundrumComponent for CarpetContourPlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::CarpetContourPlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 420.0);
        let mut read = PropReader::new(&props);
        let contours = CONTOUR_KEYS.map(|key| read.number(key));
        if contours.iter().any(Option::is_some) && contours.iter().any(Option::is_none) {
            let missing: Vec<&str> =
                CONTOUR_KEYS.into_iter().zip(contours).filter(|(_, value)| value.is_none()).map(|(key, _)| key).collect();
            read.fail(format!("Contours are set by `contourStart`, `contourEnd` and `contourSize` together. Add `{}`.",
                              missing.join("` and `")));
        }
        let [contour_start, contour_end, contour_size] = contours;
        if let (Some(start), Some(end), Some(size)) = (contour_start, contour_end, contour_size) {
            if end <= start || size <= 0.0 {
                read.fail("`contourEnd` must be greater than `contourStart`, and `contourSize` above 0.");
            }
        }
        let own = CarpetContourPlotProps { z: read.required("z", EXAMPLE_Z),
                                           x: read.input("x"),
                                           y: read.required("y", EXAMPLE_Y),
                                           positions: read.positions(&PARAMETERS),
                                           ranges: PARAMETERS.iter().map(|axis| read.range(axis, 0.0, 1.0)).collect(),
                                           samples: read.samples(DEFAULT_SAMPLES, MAX_SAMPLES),
                                           contour_start,
                                           contour_end,
                                           contour_size,
                                           fill: read.flag("fill", true),
                                           show_grid: read.flag("showGrid", true),
                                           a_label: read.text("aLabel"),
                                           b_label: read.text("bLabel"),
                                           colorbar: read.flag("colorbar", true),
                                           dataset: common.dataset.clone() };
        Ok(CarpetContourPlot { props: own,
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

    const RING: &str = "x={(a, b) => a + b} y={(a, b) => a - b} z={(a, b) => a * b}";

    #[test]
    fn contours_share_their_grid() {
        let html = render(&format!("<CarpetContourPlot {RING} samples={{2}} />\n"));
        assert_eq!(html.matches("&quot;carpet&quot;:&quot;carpet&quot;").count(), 2, "{html}");
        assert_eq!(html.matches("&quot;a&quot;:[0.0,1.0,0.0,1.0]").count(), 2, "{html}");
        assert_eq!(html.matches("&quot;b&quot;:[0.0,0.0,1.0,1.0]").count(), 2, "{html}");
        assert!(html.contains("&quot;x&quot;:[0.0,1.0,1.0,2.0]") && html.contains("&quot;z&quot;:[0.0,0.0,0.0,1.0]"), "{html}");
        assert!(html.contains("&quot;coloring&quot;:&quot;fill&quot;") && html.contains("&quot;showgrid&quot;:true"), "{html}");
    }

    #[test]
    fn the_grid_has_round_steps() {
        assert_eq!(tick_step(&[1.0, 3.0]), 0.5);
        assert_eq!(tick_step(&[0.0, 100.0]), 20.0);
        assert_eq!(tick_step(&[2.0, 2.0]), 1.0);
    }

    #[test]
    fn x_can_be_left_out() {
        let html = render("<CarpetContourPlot y={(a, b) => a - b} z={(a, b) => a * b} samples={2} />\n");
        assert!(!html.contains("&quot;x&quot;:[") && html.contains("&quot;visible&quot;:false"), "{html}");
    }

    #[test]
    fn contours_and_grid_can_be_set() {
        let html = render(&format!("<CarpetContourPlot {RING} contourStart={{0}} contourEnd={{1}} contourSize={{0.25}} fill={{false}} showGrid={{false}} />\n"));
        assert!(html.contains("&quot;autocontour&quot;:false") && html.contains("&quot;size&quot;:0.25"), "{html}");
        assert!(html.contains("&quot;coloring&quot;:&quot;lines&quot;"), "{html}");
        assert_eq!(html.matches("&quot;showticklabels&quot;:&quot;none&quot;").count(), 2, "{html}");
        let html = render(&format!("<CarpetContourPlot {RING} contourStart={{0}} />\n"));
        assert!(html.contains("Add `contourEnd` and `contourSize`"), "{html}");
    }

    #[test]
    fn explains_what_is_missing() {
        assert!(render("<CarpetContourPlot x={(a, b) => a} y={(a, b) => b} />\n").contains("z={(a, b) =&gt; a ** 2}"));
        assert!(render("<CarpetContourPlot y={[1, 2]} z={[1, 2]} a={[1, 2]} />\n").contains("Add `b`"));
    }
}
