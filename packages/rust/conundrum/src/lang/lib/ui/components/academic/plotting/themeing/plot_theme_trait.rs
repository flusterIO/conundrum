use serde::{Deserialize, Serialize};

use crate::{
    lang::lib::ui::components::academic::plotting::themeing::color_math::{Rgb, parse_hex},
    parsers::conundrum::color::{conundrum_color::ConundrumColor, css_color::CssColor},
};

/// The colors a plot draws with, in the form Plotly takes them.
///
/// Colors are CSS strings. They may be CSS variables (`var(--chart-1)`), which the page resolves,
/// so the default theme follows the app's theme and light or dark mode.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlotColorMap {
    /// One color per series (line, bar group, pie slice, marker set), repeating if there are
    /// more series than colors.
    pub colorway: Vec<String>,
    /// A continuous scale for surfaces, heat maps and colored markers, from position 0 to 1.
    pub colorscale: Vec<ColorStop>,
}

/// One stop of a continuous color scale.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ColorStop {
    /// From 0 to 1.
    pub position: f64,
    pub color: String,
}

/// Color stops from `(position, color)` pairs.
pub fn color_stops(stops: Vec<(f64, String)>) -> Vec<ColorStop> {
    stops.into_iter().map(|(position, color)| ColorStop { position, color }).collect()
}

pub trait PlotThemeTrait {
    /// The theme's own colors.
    fn to_colormap(&self) -> PlotColorMap;

    /// Accepts an arbitrary color from a plot parameter and converts it to a unique color map,
    /// using the theme as a template where it is one (`triad`, `analogous`, `monochrome`, …).
    fn from_color(&self, color: ConundrumColor) -> PlotColorMap;

    /// Accepts an arbitrary vector of colors from a plot parameter and converts it to a unique
    /// color map: the colors in order for series, and spread evenly for continuous scales.
    fn from_colors(&self, colors: Vec<ConundrumColor>) -> PlotColorMap;
}

/// The app's chart colors (`--chart-1` … `--chart-12` in conundrum.css), for output that can't
/// resolve CSS variables (the terminal).
pub const CHART_COLORS_LIGHT: [&str; 12] = ["#1a5f8e", "#c16a26", "#2f4f4f", "#4b2e83", "#d35400", "#001f3f", "#3e8e41",
                                           "#8e2430", "#c19a6b", "#4b4b4b", "#004d99", "#a0522d"];
pub const CHART_COLORS_DARK: [&str; 12] = ["#a0c4da", "#ffd580", "#a3d6a7", "#b5a4e2", "#ffb6c1", "#6a8d9d", "#a4e3a4",
                                          "#e67e80", "#f5f5dc", "#d3d3d3", "#87ceeb", "#e99675"];

/// A color as RGB, when it's a concrete color (not a CSS variable or emphasis).
pub fn conundrum_color_rgb(color: &ConundrumColor) -> Option<Rgb> {
    match color {
        ConundrumColor::Css(c) => css_color_rgb(c),
        _ => None,
    }
}

fn css_color_rgb(color: &CssColor) -> Option<Rgb> {
    match color.0.to_rgb().ok()? {
        lightningcss::values::color::CssColor::RGBA(c) => Some((c.red, c.green, c.blue)),
        _ => None,
    }
}

/// Resolves one CSS color string from a color map to RGB: hex, any CSS color, or one of the app's
/// chart variables (in light or dark mode). Other variables are `None`.
pub fn css_string_rgb(color: &str, dark: bool) -> Option<Rgb> {
    if let Some(rgb) = parse_hex(color) {
        return Some(rgb);
    }
    if let Some(n) = color.trim()
                          .strip_prefix("var(--chart-")
                          .and_then(|rest| rest.strip_suffix(')'))
                          .and_then(|n| n.parse::<usize>().ok())
    {
        let palette = if dark { CHART_COLORS_DARK } else { CHART_COLORS_LIGHT };
        return palette.get(n.checked_sub(1)?).and_then(|c| parse_hex(c));
    }
    CssColor::try_from(color).ok().and_then(|c| css_color_rgb(&c))
}

impl PlotColorMap {
    /// The series colors as RGB, for the terminal. Colors that can't be resolved fall back to the
    /// app's chart colors.
    pub fn resolved_colorway(&self, dark: bool) -> Vec<Rgb> {
        let fallback = if dark { CHART_COLORS_DARK } else { CHART_COLORS_LIGHT };
        self.colorway
            .iter()
            .enumerate()
            .map(|(i, c)| {
                css_string_rgb(c, dark).unwrap_or_else(|| parse_hex(fallback[i % fallback.len()]).unwrap_or((128, 128, 128)))
            })
            .collect()
    }
}
