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
                vector_field::{VectorFieldData, color_bands, color_range},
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

const DEFAULT_SAMPLES: u32 = 6;
const MAX_SAMPLES: u32 = 15;

/// ## VectorFieldPlot
///
/// Arrows showing a field's direction and strength through space, drawn by plotly.js as cones: drag to
/// rotate, scroll to zoom, hover for the vector. Plotly sizes cones by magnitude and colors them the
/// same way, so each band of color is its own trace, which lets `normalize` make them all one size
/// while their colors still show the magnitude.
///
/// The full user-facing documentation lives in `embedded/component_docs/vector-field-plot-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <VectorFieldPlot u={(x, y, z) => -y} v={(x, y, z) => x} w={(x, y, z) => 0.2 * z} normalize />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VectorFieldPlot {
    pub common: PlotCommonProps,
    pub props: VectorFieldData,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl VectorFieldPlot {
    pub fn is_block_level(&self) -> bool {
        true
    }

    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl PlotlyPlot for VectorFieldPlot {
    fn plot_name(&self) -> &'static str {
        "VectorFieldPlot"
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
        let field = self.props.resolve(res, MAX_SAMPLES)?;
        let mut traces: Vec<Value> =
            color_bands(&field.vectors).into_iter()
                                       .map(|(place, band)| {
                                           let at = |axis: usize| band.iter().map(|v| v.at[axis]).collect::<Vec<f64>>();
                                           let drawn = |axis: usize| {
                                               band.iter().map(|v| v.vector[axis] * field.scale).collect::<Vec<f64>>()
                                           };
                                           json!({
                                               "type": "cone",
                                               "x": at(0),
                                               "y": at(1),
                                               "z": at(2),
                                               "u": drawn(0),
                                               "v": drawn(1),
                                               "w": drawn(2),
                                               // A cone is as long as its vector, whatever else is in its trace.
                                               "sizemode": "raw",
                                               "sizeref": 1,
                                               "anchor": "center",
                                               "showscale": false,
                                               "hoverinfo": "text",
                                               "text": band.iter().map(|v| field.hover(v, 3)).collect::<Vec<String>>(),
                                               "cdrmColor": place,
                                           })
                                       })
                                       .collect();
        if let Some((min, max)) = color_range(&field.vectors).filter(|_| self.props.colorbar) {
            // Each cone trace has one color, so an invisible one holds the scale.
            let [x, y, z] = field.vectors[0].at;
            traces.push(json!({
                      "type": "scatter3d",
                      "mode": "markers",
                      "x": [x, x],
                      "y": [y, y],
                      "z": [z, z],
                      "hoverinfo": "skip",
                      "marker": { "size": 0, "opacity": 0, "color": [min, max], "cmin": min, "cmax": max, "showscale": true },
                  }));
        }
        Ok(PlotFigure { traces,
                        layout: json!({ "showlegend": false }) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        format!("[Vector field: {}{}]", title, self.props.describe())
    }
}

impl HtmlJsComponentResult for VectorFieldPlot {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for VectorFieldPlot {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for VectorFieldPlot {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for VectorFieldPlot {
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

impl ConundrumComponent for VectorFieldPlot {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::VectorFieldPlot)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let mut common = PlotCommonProps::from_props(&props, &state, 480.0);
        let mut read = PropReader::new(&props);
        let data = VectorFieldData::from_props(&mut read, 3, DEFAULT_SAMPLES, MAX_SAMPLES, common.dataset.clone());
        if data.colored_by_column() {
            common.theme.error = None;
        }
        Ok(VectorFieldPlot { props: data,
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
        parsers::conundrum::logic::{string::conundrum_string::ConundrumString, token::ConundrumLogicToken},
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    fn render(content: &str) -> String {
        let mut input = wrap_test_conundrum_content(content);
        let elements = parse_elements(&mut input).unwrap_or_else(|e| panic!("Parses {:?}: {:?}", content, e));
        elements.iter()
                .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                .collect()
    }

    const SPIN: &str = "u={(x, y, z) => -y} v={(x, y, z) => x} w={(x, y, z) => 0.2 * z}";

    #[test]
    fn draws_equal_cones_colored_by_magnitude() {
        let html = render(&format!("<VectorFieldPlot {SPIN} normalize samples={{4}} />\n"));
        let cones = html.matches("&quot;type&quot;:&quot;cone&quot;").count();
        assert!(cones > 1, "One trace for each color: {html}");
        for setting in ["&quot;sizemode&quot;:&quot;raw&quot;", "&quot;anchor&quot;:&quot;center&quot;", "&quot;cdrmColor&quot;", "&quot;showscale&quot;:false"] {
            assert_eq!(html.matches(setting).count(), cones, "{setting}");
        }
        assert_eq!(html.matches("&quot;scatter3d&quot;").count(), 1, "One trace holds the scale");
        let html = render(&format!("<VectorFieldPlot {SPIN} colorbar={{false}} />\n"));
        assert!(!html.contains("&quot;scatter3d&quot;"), "{html}");
    }

    #[test]
    fn normalizes_to_a_length() {
        let arrow = "x={[0]} y={[0]} z={[0]} u={[3]} v={[4]} w={[0]}";
        let html = render(&format!("<VectorFieldPlot {arrow} normalize={{2}} />\n"));
        assert!(html.contains("&quot;u&quot;:[1.2") && html.contains("&quot;v&quot;:[1.6"), "{html}");
        assert!(html.contains("magnitude: 5"), "Hovering shows the vector as it was given: {html}");
        let html = render(&format!("<VectorFieldPlot {arrow} normalize={{-1}} />\n"));
        assert!(html.contains("cdrm-plot-error") && html.contains("normalize={1}"), "{html}");
    }

    #[test]
    fn colors_come_from_numbers() {
        let arrows = "x={[0, 1]} y={[0, 1]} z={[0, 1]} u={[3, 1]} v={[4, 1]} w={0}";
        let html = render(&format!("<VectorFieldPlot {arrows} color={{[10, 20]}} />\n"));
        assert!(html.contains("&quot;cmin&quot;:10.0") && html.contains("&quot;cmax&quot;:20.0"), "{html}");
        let html = render(&format!("<VectorFieldPlot {arrows} color={{[10, 20, 30]}} />\n"));
        assert!(html.contains("3 values") && html.contains("2 vectors"), "{html}");
        let html = render(&format!("<VectorFieldPlot {arrows} color=\"#e11d48\" />\n"));
        assert!(!html.contains("cdrm-plot-error") && html.contains("magnitude"), "A color is the theme's: {html}");
    }

    #[test]
    fn holds_the_number_of_cones() {
        let input = wrap_test_conundrum_content("");
        let props = ConundrumObject::default();
        props.data.insert("samples".into(), ParsedElement::Logic(ConundrumLogicToken::String(ConundrumString("40".into()))));
        let plot = VectorFieldPlot::from_props(props, None, Arc::clone(&input.state)).expect("Reads");
        assert_eq!(plot.props.samples, 15);
    }

    #[test]
    fn explains_what_is_missing() {
        assert!(render("<VectorFieldPlot u={(x, y, z) => x} v={(x, y, z) => y} />\n").contains("w={(x, y, z) =&gt; x - y}"));
        assert!(render("<VectorFieldPlot x={[1]} u={[1]} v={[1]} w={[1]} />\n").contains("Add `y`"));
        assert!(render("<VectorFieldPlot u={0} v={0} w={0} />\n").contains("nothing to draw"));
        assert!(render("<VectorFieldPlot u={(x) => x} v={0} w={0} />\n").contains("3 parameters"));
    }
}
