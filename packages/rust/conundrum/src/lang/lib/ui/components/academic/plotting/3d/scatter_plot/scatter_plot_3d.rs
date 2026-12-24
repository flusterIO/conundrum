use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, PlotInput, get_number, get_string},
                plot_render::{render_plot_html, render_plot_markdown, render_plot_plain_text, render_plot_terminal},
                
                plotly_plot::{PlotFigure, PlotlyPlot},
                xyz_points::XyzData,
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

/// The plot's own properties.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct ScatterPlot3dProps {
    pub data: XyzData,
    pub label: Option<String>,
    /// Marker size in pixels.
    pub size: f64,
    /// Colors each point by a value: an array, a column, or a function of x, y and z.
    pub color_by: Option<PlotInput>,
    pub opacity: Option<f64>,
}

/// ## ScatterPlot3D
///
/// Points in 3D space, drawn by plotly.js: drag to rotate, scroll to zoom, hover for values.
///
/// The full user-facing documentation lives in `embedded/component_docs/scatter-plot-3d-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <ScatterPlot3D data="iris" x="sepal_length" y="sepal_width" z="petal_length" colorBy="petal_width" />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScatterPlot3d {
    pub common: PlotCommonProps,
    pub props: ScatterPlot3dProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl ScatterPlot3d {
    pub fn is_block_level(&self) -> bool {
        true
    }
}

impl PlotlyPlot for ScatterPlot3d {
    fn plot_name(&self) -> &'static str {
        "ScatterPlot3D"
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
        let mut inputs = p.data.inputs();
        if let Some(c) = &p.color_by {
            inputs.push(("colorBy", c));
        }
        let ctx = PlotContext::new(res, p.data.dataset.as_deref(), &inputs)?;
        let points = p.data.resolve(&ctx)?;
        let mut marker = json!({ "size": p.size });
        if let Some(opacity) = p.opacity {
            marker["opacity"] = json!(opacity);
        }
        if let Some(input) = &p.color_by {
            let colors = if input.as_function().is_some() {
                ctx.numbers("colorBy", input, &[("x", &points.x), ("y", &points.y), ("z", &points.z)])?
            } else {
                ctx.numbers("colorBy", input, &[])?
            };
            marker["color"] = json!(colors);
            marker["showscale"] = json!(true);
        }
        let mut trace = json!({ "type": "scatter3d", "mode": "markers", "x": points.x, "y": points.y, "z": points.z, "marker": marker });
        points.add_errors(&mut trace);
        if let Some(label) = &p.label {
            trace["name"] = json!(label);
        }
        Ok(PlotFigure { traces: vec![trace],
                        layout: json!({}) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        let colored = self.props
                          .color_by
                          .as_ref()
                          .map(|c| format!(", colored by {}", c.describe()))
                          .unwrap_or_default();
        format!("[3D scatter plot: {}{}{}]", title, self.props.data.describe(), colored)
    }
}

impl ScatterPlot3d {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for ScatterPlot3d {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for ScatterPlot3d {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for ScatterPlot3d {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for ScatterPlot3d {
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

impl ConundrumComponent for ScatterPlot3d {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::ScatterPlot3D)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 480.0);
        let (data, mut prop_error) = XyzData::from_props(&props, common.dataset.clone());
        let color_by = match PlotInput::from_props(&props, "colorBy") {
            Some(Ok(input)) => Some(input),
            Some(Err(e)) => {
                prop_error.get_or_insert(e);
                None
            }
            None => None,
        };
        Ok(ScatterPlot3d { props: ScatterPlot3dProps { data,
                                                       label: get_string(&props, "label"),
                                                       size: get_number(&props, "size").unwrap_or(4.0),
                                                       color_by,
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
    fn computes_z_from_x_and_y() {
        let html = render("<ScatterPlot3D x={[1, 2]} y={[3, 4]} z={(x, y) => x * y} />\n");
        assert!(html.contains("[3.0,8.0]"), "{}", html);
    }
}
