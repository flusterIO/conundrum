use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                plotly_plot::{PlotFigure, PlotlyPlot},
                prop_reader::PropReader,
                vector_field::{FieldVector, VectorFieldData, color_bands, color_range},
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

const DEFAULT_SAMPLES: u32 = 15;
const MAX_SAMPLES: u32 = 60;
/// An arrowhead's length in pixels.
const HEAD_SIZE: u32 = 9;

/// ## QuiverPlot
///
/// Arrows showing a field's direction and strength on a plane, drawn by plotly.js. Each arrow starts at
/// its point. Arrowheads are markers turned along their line, so they keep their shape whatever the
/// axes' scales.
///
/// The full user-facing documentation lives in `embedded/component_docs/quiver-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <QuiverPlot u={(x, y) => -y} v={(x, y) => x} normalize />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QuiverPlot {
    pub common: PlotCommonProps,
    pub props: VectorFieldData,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

/// Arrows as one line trace with gaps between them, and a turned marker at the end of each.
fn arrows(vectors: &[&FieldVector], scale: f64) -> Value {
    let along = |axis: usize| -> Vec<Option<f64>> {
        vectors.iter().flat_map(|v| [Some(v.at[axis]), Some(v.at[axis] + v.vector[axis] * scale), None]).collect()
    };
    json!({
        "type": "scatter",
        "mode": "lines+markers",
        "x": along(0),
        "y": along(1),
        "line": { "width": 1.5 },
        "marker": {
            "symbol": "arrow",
            "angleref": "previous",
            "size": vectors.iter().flat_map(|_| [0, HEAD_SIZE, 0]).collect::<Vec<u32>>(),
            "opacity": 1,
            "line": { "width": 0 },
        },
        "hoverinfo": "text",
        // For PDFs, which draw arrows themselves.
        "cdrmArrows": true,
    })
}

impl QuiverPlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl PlotlyPlot for QuiverPlot {
    fn plot_name(&self) -> &'static str {
        "QuiverPlot"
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
        let field = self.props.resolve(res, MAX_SAMPLES)?;
        let mut traces: Vec<Value> = color_bands(&field.vectors).into_iter()
                                                                .map(|(place, band)| {
                                                                    let mut trace = arrows(&band, field.scale);
                                                                    // The same at both ends, and nothing in the gap after.
                                                                    let text = |v: &&FieldVector| {
                                                                        let text = Some(field.hover(v, 2));
                                                                        [text.clone(), text, None]
                                                                    };
                                                                    trace["text"] = json!(band.iter().flat_map(text).collect::<Vec<_>>());
                                                                    trace["cdrmColor"] = json!(place);
                                                                    trace
                                                                })
                                                                .collect();
        if let Some((min, max)) = color_range(&field.vectors).filter(|_| self.props.colorbar) {
            // Each trace has one color, so an invisible one holds the scale.
            let [x, y, _] = field.vectors[0].at;
            traces.push(json!({
                      "type": "scatter",
                      "mode": "markers",
                      "x": [x, x],
                      "y": [y, y],
                      "hoverinfo": "skip",
                      "marker": { "size": 0, "opacity": 0, "color": [min, max], "cmin": min, "cmax": max, "showscale": true },
                  }));
        }
        Ok(PlotFigure { traces,
                        layout: json!({ "showlegend": false }) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        format!("[Quiver plot: {}{}]", title, self.props.describe())
    }
}

impl HtmlJsComponentResult for QuiverPlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for QuiverPlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for QuiverPlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for QuiverPlot {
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

impl ConundrumComponent for QuiverPlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::QuiverPlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let mut common = PlotCommonProps::from_props(&props, &state, 420.0);
        let mut read = PropReader::new(&props);
        let data = VectorFieldData::from_props(&mut read, 2, DEFAULT_SAMPLES, MAX_SAMPLES, common.dataset.clone());
        if data.colored_by_column() {
            common.theme.error = None;
        }
        Ok(QuiverPlot { props: data,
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
    fn arrows_start_at_their_points() {
        let html = render("<QuiverPlot x={[1, 2]} y={[1, 1]} u={[3, 3]} v={[4, 4]} normalize={2} />\n");
        assert_eq!(html.matches("&quot;cdrmArrows&quot;:true").count(), 1, "Equal magnitudes share a color: {html}");
        assert!(html.contains("&quot;size&quot;:[0,9,0,0,9,0]") && html.contains("&quot;angleref&quot;:&quot;previous&quot;"), "{html}");
        // From 1 to 1 + 2 * 3/5, then a gap.
        assert!(html.contains("&quot;x&quot;:[1.0,2.2,null,2.0,3.2,null]"), "{html}");
        assert!(!html.contains("&quot;showscale&quot;:true"), "One color needs no scale: {html}");
    }

    #[test]
    fn colors_show_the_magnitude() {
        let html = render("<QuiverPlot u={(x, y) => -y} v={(x, y) => x} normalize />\n");
        assert!(html.matches("&quot;cdrmColor&quot;").count() > 5, "{html}");
        assert_eq!(html.matches("&quot;showscale&quot;:true").count(), 1, "{html}");
        assert!(!render("<QuiverPlot u={(x, y) => -y} v={(x, y) => x} colorbar={false} />\n").contains("&quot;showscale&quot;:true"));
    }

    #[test]
    fn explains_what_is_missing() {
        assert!(render("<QuiverPlot u={(x, y) => x} />\n").contains("v={(x, y) =&gt; x - y}"));
        assert!(render("<QuiverPlot u={[1, 2]} v={[1, 2]} x={[1]} y={[1, 2]} />\n").contains("1, 2"));
    }
}
