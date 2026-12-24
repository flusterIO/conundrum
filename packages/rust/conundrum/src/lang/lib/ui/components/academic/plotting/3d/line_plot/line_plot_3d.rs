use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::plotting::plot_core::{
                plot_common_props::PlotCommonProps,
                plot_data::{PlotContext, get_bool, get_string},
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
pub struct LinePlot3dProps {
    pub data: XyzData,
    pub label: Option<String>,
    /// Mark each point.
    pub markers: bool,
    /// Color the line along its length with the theme's color scale.
    pub gradient: bool,
}

/// ## LinePlot3D
///
/// A curve through 3D space, drawn by plotly.js: drag to rotate, scroll to zoom, hover for values.
/// Usually a parametric curve (`xt`, `yt`, `zt` as functions of t), or points from arrays or a
/// dataset.
///
/// The full user-facing documentation lives in `embedded/component_docs/line-plot-3d-full.mdx`.
///
/// ### Example
///
/// ```tsx
/// <LinePlot3D xt={(t) => cos(t)} yt={(t) => sin(t)} zt={(t) => t / 6} tMax={18.85} />
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LinePlot3d {
    pub common: PlotCommonProps,
    pub props: LinePlot3dProps,
    /// A problem with the properties, shown instead of the plot.
    pub prop_error: Option<String>,
}

impl LinePlot3d {
    pub fn is_block_level(&self) -> bool {
        true
    }
}

impl PlotlyPlot for LinePlot3d {
    fn plot_name(&self) -> &'static str {
        "LinePlot3D"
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
        let ctx = PlotContext::new(res, p.data.dataset.as_deref(), &p.data.inputs())?;
        let points = p.data.resolve(&ctx)?;
        let mut line = json!({ "width": 4 });
        if p.gradient {
            line["color"] = json!(points.z);
        }
        let mut trace = json!({
            "type": "scatter3d",
            "mode": if p.markers { "lines+markers" } else { "lines" },
            "x": points.x,
            "y": points.y,
            "z": points.z,
            "line": line,
            "marker": { "size": 3 },
        });
        points.add_errors(&mut trace);
        if let Some(label) = &p.label {
            trace["name"] = json!(label);
        }
        Ok(PlotFigure { traces: vec![trace],
                        layout: json!({}) })
    }

    fn describe(&self) -> String {
        let title = self.common.title_source.clone().map(|t| format!("{} — ", t)).unwrap_or_default();
        format!("[3D line plot: {}{}]", title, self.props.data.describe())
    }
}

impl LinePlot3d {
    pub fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_terminal(self, res)
    }
}

impl HtmlJsComponentResult for LinePlot3d {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_html(self, res)
    }
}

impl MarkdownComponentResult for LinePlot3d {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_markdown(self, res)
    }
}

impl PlainTextComponentResult for LinePlot3d {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_plot_plain_text(self, res)
    }
}

impl ConundrumComponentResult for LinePlot3d {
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

impl ConundrumComponent for LinePlot3d {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::LinePlot3D)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let common = PlotCommonProps::from_props(&props, &state, 480.0);
        let (data, prop_error) = XyzData::from_props(&props, common.dataset.clone());
        Ok(LinePlot3d { props: LinePlot3dProps { data,
                                                 label: get_string(&props, "label"),
                                                 markers: get_bool(&props, "markers").unwrap_or(false),
                                                 gradient: get_bool(&props, "gradient").unwrap_or(false) },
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
    fn draws_a_helix() {
        let html = render("<LinePlot3D xt={(t) => cos(t)} yt={(t) => sin(t)} zt={(t) => t} samples={4} />\n");
        assert!(html.contains("&quot;scatter3d&quot;") && html.contains("&quot;is3d&quot;:true"), "{}", html);
    }
}
