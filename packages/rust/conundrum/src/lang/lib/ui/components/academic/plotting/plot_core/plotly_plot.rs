use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::plot_common_props::PlotCommonProps,
        runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ArcState},
    },
};

/// A plot's data, ready for Plotly: its traces, and the layout settings specific to its kind
/// (bar mode, 3D axes, …). This is what's cached.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlotFigure {
    pub traces: Vec<Value>,
    pub layout: Value,
}

/// ## Plotly plots
///
/// Every plot component implements this, and gets its HTML, markdown, plain text and terminal
/// output from [`plot_render`](super::plot_render): a plain `<figure>` holding the Plotly spec,
/// which the `plot` glue script draws with plotly.js, interactive and themed to the page.
pub trait PlotlyPlot {
    /// The component's name, for messages (`LinePlot`).
    fn plot_name(&self) -> &'static str;

    fn common(&self) -> &PlotCommonProps;

    /// A problem with the properties, shown instead of the plot.
    fn prop_error(&self) -> Option<&str>;

    /// The plot's own properties (everything but the [`PlotCommonProps`]), serialized. It's part
    /// of the cache key, so the cached figure is rebuilt when any of them change, and never for
    /// a change to the theme, caption, title or labels.
    fn data_key(&self) -> String;

    /// Builds the traces, running the plot's functions. Called only on a cache miss.
    fn build_figure(&self, res: &ArcState) -> Result<PlotFigure, String>;

    /// A short description of what's plotted, for text output and AI input.
    fn describe(&self) -> String;

    /// Whether the plot is 3D, drawn in a Plotly `scene`.
    fn is_3d(&self) -> bool {
        false
    }

    /// Whether the plot goes around a center (Plotly's `polar`) instead of along x and y.
    fn is_polar(&self) -> bool {
        false
    }

    /// The plot drawn for the terminal, if this kind of plot can be. `None` shows a placeholder.
    fn to_terminal_plot(&self, _res: &ArcState, _figure: &PlotFigure) -> Option<ConundrumModalResult<String>> {
        None
    }
}
