use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{
    output::parsing_result::asset_reference_result::AssetType,
    lang::{
        lib::ui::{
            components::academic::{
                figure_reference::figure_caption::{figure_dom_id, register_figure},
                plotting::{
                    plot_core::{
                        plot_camera::PlotCamera,
                        plot_data::{get_bool, get_number, get_string, resolve_expressions},
                    },
                    themeing::plot_theme_props::PlotThemeProps,
                },
            },
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
            ui_types::children::Children,
        },
        runtime::traits::conundrum_input::ArcState,
    },
    parsers::conundrum::logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
};

/// ## Common plot properties
///
/// The properties every plot shares, none of which change the plot's data (so they never
/// invalidate the cache):
///
/// - `id`: makes the plot a numbered figure (`Figure n`) that `FigRef` can reference.
/// - `caption`: Conundrum (markdown, math, …) under the plot.
/// - `title`: Conundrum above the plot, rendered like the caption rather than by Plotly, so math
///   and emphasis work.
/// - `xLabel`, `yLabel`, `zLabel`: off unless given.
/// - `height` in pixels, `legend` (shown for more than one series by default), `grid`
///   (default true), `logX`, `logY`.
/// - Axis scale: `equalAxes` (one unit is the same length on every axis), `yScale` and `zScale`
///   (how long a y or z unit is next to an x unit), and `cube` (3D: a cube whatever the data).
///   See [`PlotAxisScale`].
/// - `camera` (3D): where the plot is seen from first. See [`PlotCamera`].
/// - `hideButtons`: leaves out the buttons that appear over the plot.
/// - `theme`, `lightTheme`, `darkTheme`, `color`, `colors`: see [`PlotThemeProps`].
/// - `data`: the name of a dataset that string properties name columns of.
///
/// Plots are plain by default: no border, card, title or caption.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PlotCommonProps {
    /// The DOM id: `fig-<id>` for a numbered figure, generated otherwise.
    pub dom_id: String,
    /// The user's `id`.
    pub figure_id: Option<String>,
    /// The figure's zero based index, when it has an `id`.
    pub figure_index: Option<u32>,
    pub caption: Option<Children>,
    /// The title, compiled as Conundrum.
    pub title: Option<Children>,
    /// The title as written, for descriptions.
    pub title_source: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub z_label: Option<String>,
    pub height: f64,
    pub legend: Option<bool>,
    pub grid: bool,
    pub log_x: bool,
    pub log_y: bool,
    pub axis_scale: PlotAxisScale,
    pub camera: Option<PlotCamera>,
    pub hide_buttons: bool,
    /// A problem with one of these properties, shown instead of the plot.
    pub error: Option<String>,
    pub theme: PlotThemeProps,
    /// The `data` property: the dataset that column names refer to.
    pub dataset: Option<String>,
}

impl PlotCommonProps {
    pub fn from_props(props: &ConundrumObject, state: &ArcState, default_height: f64) -> PlotCommonProps {
        // Every plot reads these first, so expression properties (`x={x}`) become values here,
        // before the plot reads its data.
        resolve_expressions(props, state);
        let figure_id = get_string(props, "id").map(|id| id.trim().to_string());
        let figure_index = register_figure(state, figure_id.as_deref());
        let dom_id = match &figure_id {
            Some(id) => figure_dom_id(id),
            None => state.write_arc().dom.new_id().value(),
        };
        let caption = conundrum_prop(props, "caption", state);
        let title = conundrum_prop(props, "title", state);
        // Recorded while the properties are read, like other assets: rendering runs in parallel
        // and mustn't write to the parse state.
        let dataset = get_string(props, "data");
        if let Some(name) = &dataset {
            state.write_arc().data.add_asset(AssetType::Dataset, name);
        }
        let (camera, error) = match PlotCamera::from_props(props) {
            Ok(camera) => (camera, None),
            Err(problem) => (None, Some(problem)),
        };
        PlotCommonProps { dom_id,
                          figure_id,
                          figure_index,
                          caption,
                          title,
                          title_source: get_string(props, "title"),
                          x_label: get_string(props, "xLabel"),
                          y_label: get_string(props, "yLabel"),
                          z_label: get_string(props, "zLabel"),
                          height: get_number(props, "height").filter(|h| *h > 40.0).unwrap_or(default_height),
                          legend: get_bool(props, "legend"),
                          grid: get_bool(props, "grid").unwrap_or(true),
                          log_x: get_bool(props, "logX").unwrap_or(false),
                          log_y: get_bool(props, "logY").unwrap_or(false),
                          axis_scale: PlotAxisScale::from_props(props),
                          camera,
                          hide_buttons: get_bool(props, "hideButtons").unwrap_or(false),
                          error,
                          theme: PlotThemeProps::from_props(props),
                          dataset }
    }
}

/// A property written as Conundrum (`caption="An *italic* $x^2$"` or `caption={…}`), compiled.
fn conundrum_prop(props: &ConundrumObject, key: &str, state: &ArcState) -> Option<Children> {
    match Children::from_jsx_props(props, key) {
        Ok(c) => Some(c),
        Err(_) => ConundrumString::from_jsx_props(props, key).ok()
                                                             .and_then(|s| s.to_children(Arc::clone(state)).ok()),
    }
}

/// ## Axis scale
///
/// How long a unit is on each axis, compared with the x axis. By default every axis is stretched
/// to fill the plot.
///
/// - `equalAxes`: one unit is the same length on every axis, so circles are round and slopes
///   are true. Plotly widens whichever range it needs to.
/// - `yScale={2}`, `zScale={0.5}`: one y (or z) unit is that many times as long as an x unit.
///   Either one fixes the ratio, so `equalAxes` isn't needed with them.
/// - `cube` (3D): the box is a cube, whatever the ranges of the data.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlotAxisScale {
    pub mode: PlotAxisMode,
    /// How many times as long a y unit is as an x unit, in [`PlotAxisMode::Ratio`].
    pub y: f64,
    /// How many times as long a z unit is as an x unit, in [`PlotAxisMode::Ratio`] (3D).
    pub z: f64,
}

#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlotAxisMode {
    /// Each axis fills the plot.
    Auto,
    /// Units keep the ratios in [`PlotAxisScale`] (`1` for `equalAxes`).
    Ratio,
    /// 3D only: the box is a cube.
    Cube,
}

impl PlotAxisScale {
    pub fn from_props(props: &ConundrumObject) -> PlotAxisScale {
        let positive = |key: &str| get_number(props, key).filter(|n| n.is_finite() && *n > 0.0);
        let (y, z) = (positive("yScale"), positive("zScale"));
        let mode = if y.is_some() || z.is_some() || get_bool(props, "equalAxes").unwrap_or(false) {
            PlotAxisMode::Ratio
        } else if get_bool(props, "cube").unwrap_or(false) {
            PlotAxisMode::Cube
        } else {
            PlotAxisMode::Auto
        };
        PlotAxisScale { mode,
                        y: y.unwrap_or(1.0),
                        z: z.unwrap_or(1.0) }
    }
}
