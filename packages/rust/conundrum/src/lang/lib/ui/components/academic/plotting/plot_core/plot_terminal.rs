use serde_json::Value;

use crate::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::{
            plot_common_props::PlotCommonProps, plotly_plot::PlotFigure,
        },
        runtime::traits::conundrum_input::ArcState,
    },
    output::text::{
        ansi,
        terminal_plot::{TerminalSeries, axis_ranges, render_braille_plot},
    },
};

fn numbers(trace: &Value, key: &str) -> Option<Vec<f64>> {
    trace.get(key)?.as_array().map(|values| values.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
}

/// The x/y points of every trace with numeric `x` and `y` (category axes are skipped).
pub fn trace_points(figure: &PlotFigure) -> Vec<TerminalSeries> {
    figure.traces
          .iter()
          .filter_map(|trace| {
              let x = numbers(trace, "x")?;
              let y = numbers(trace, "y")?;
              if trace.get("x")?.as_array()?.iter().any(|v| v.is_string()) {
                  return None;
              }
              Some(TerminalSeries { label: trace.get("name").and_then(|n| n.as_str()).map(str::to_string),
                               points: x.into_iter().zip(y).collect() })
          })
          .collect()
}

/// The plot's rows: about one per 20px of the web plot's height.
fn plot_rows(common: &PlotCommonProps) -> usize {
    (common.height / 20.0).round().clamp(6.0, 30.0) as usize
}

/// Line and scatter plots for the terminal: an image where the terminal can show one, Braille
/// characters otherwise.
pub fn terminal_xy_plot(res: &ArcState,
                        figure: &PlotFigure,
                        common: &PlotCommonProps,
                        x_range: Option<(f64, f64)>,
                        y_min: Option<f64>,
                        y_max: Option<f64>,
                        markers: bool)
                        -> Option<String> {
    let series = trace_points(figure);
    let finite: Vec<(f64, f64)> = series.iter()
                                        .flat_map(|s| s.points.iter().copied())
                                        .filter(|(x, y)| x.is_finite() && y.is_finite())
                                        .collect();
    if finite.is_empty() {
        return None;
    }
    let (x, y) = axis_ranges(&finite, x_range, y_min, y_max);
    if let Some(image) = images::xy_plot(res, &series, x, y, common, markers) {
        return Some(image);
    }
    let mut out = render_braille_plot(&series, x, y, 64, plot_rows(common));
    if let Some(label) = &common.x_label {
        out += &format!("\n{}", ansi::dim(label));
    }
    Some(out)
}

/// A pie chart for the terminal: an image where the terminal can show one, labeled bars with
/// percentages otherwise.
pub fn terminal_pie(res: &ArcState, labels: &[String], values: &[f64], hole: f64, common: &PlotCommonProps) -> String {
    images::pie(res, labels, values, hole, common).unwrap_or_else(|| text_pie(labels, values))
}

/// A pie chart as labeled bars with percentages.
pub fn text_pie(labels: &[String], values: &[f64]) -> String {
    let total: f64 = values.iter().filter(|v| v.is_finite() && **v > 0.0).sum();
    if total <= 0.0 {
        return ansi::dim("(no positive values)");
    }
    let width = labels.iter().map(|l| l.chars().count()).max().unwrap_or(0).min(24);
    let colors = [ansi::AnsiColor::Blue,
                  ansi::AnsiColor::Yellow,
                  ansi::AnsiColor::Green,
                  ansi::AnsiColor::Magenta,
                  ansi::AnsiColor::Cyan,
                  ansi::AnsiColor::Red];
    labels.iter()
          .zip(values)
          .enumerate()
          .map(|(i, (label, value))| {
              let share = if value.is_finite() && *value > 0.0 { value / total } else { 0.0 };
              let bar = "█".repeat((share * 40.0).round() as usize);
              let label: String = label.chars().take(24).collect();
              format!("{:<width$}  {} {:.1}%",
                      label,
                      ansi::fg(colors[i % colors.len()].clone(), &bar),
                      share * 100.0,
                      width = width)
          })
          .collect::<Vec<String>>()
          .join("\n")
}

/// A bar chart as rows of labeled bars, one block per series.
pub fn text_bars(labels: &[String], series: &[(Option<String>, Vec<f64>)]) -> String {
    let max = series.iter()
                    .flat_map(|s| s.1.iter())
                    .filter(|v| v.is_finite())
                    .fold(0.0_f64, |m, v| m.max(v.abs()));
    if max <= 0.0 {
        return ansi::dim("(no values)");
    }
    let width = labels.iter().map(|l| l.chars().count()).max().unwrap_or(0).min(24);
    let colors = [ansi::AnsiColor::Blue, ansi::AnsiColor::Yellow, ansi::AnsiColor::Green, ansi::AnsiColor::Magenta];
    let mut blocks = Vec::new();
    for (i, (name, values)) in series.iter().enumerate() {
        let mut lines = Vec::new();
        if let Some(name) = name.as_ref().filter(|_| series.len() > 1) {
            lines.push(ansi::bold(name));
        }
        for (label, value) in labels.iter().zip(values) {
            let bar = if value.is_finite() { "█".repeat((value.abs() / max * 40.0).round() as usize) } else { String::new() };
            let label: String = label.chars().take(24).collect();
            lines.push(format!("{:<width$}  {} {}",
                               label,
                               ansi::fg(colors[i % colors.len()], &bar),
                               crate::parsers::conundrum::rhai::rhai_value_format::format_float(*value),
                               width = width));
        }
        blocks.push(lines.join("\n"));
    }
    blocks.join("\n\n")
}

/// Plots as images, with the `terminal_graphics` feature in a terminal that can show them.
#[cfg(feature = "terminal_graphics")]
mod images {
    use super::*;
    use crate::output::text::{
        terminal_graphics::{block_image, graphics},
        terminal_plot_image::{ImageSeries, PlotImageStyle, pie_png, xy_plot_png},
    };

    /// The image size for the terminal's cells, with the theme's colors for its background.
    fn image_style(res: &ArcState, common: &PlotCommonProps) -> Option<(PlotImageStyle, u16, bool)> {
        let g = graphics(res)?;
        let (cell_w, cell_h) = g.cell_px.map(|(w, h)| (w as u32, h as u32)).unwrap_or((10, 20));
        let cols = res.read_arc().terminal_width.unwrap_or(80).clamp(40, 110).saturating_sub(4) as u32;
        let rows = plot_rows(common) as u32;
        let (r, g_, b) = g.foreground;
        // Light text means a dark terminal.
        let dark = (r as u32 + g_ as u32 + b as u32) > 384;
        let colors = if dark { &common.theme.dark } else { &common.theme.light }.resolved_colorway(dark);
        Some((PlotImageStyle { width: cols * cell_w,
                               height: rows * cell_h,
                               font_px: cell_h as f64 / 1.45,
                               foreground: g.foreground,
                               colors },
              rows as u16,
              g.cell_px.is_some()))
    }

    pub fn xy_plot(res: &ArcState,
                   series: &[TerminalSeries],
                   x: (f64, f64),
                   y: (f64, f64),
                   common: &PlotCommonProps,
                   markers: bool)
                   -> Option<String> {
        let (style, rows, native) = image_style(res, common)?;
        let series: Vec<ImageSeries> = series.iter()
                                             .map(|s| ImageSeries { label: s.label.clone(),
                                                                    points: s.points.clone() })
                                             .collect();
        let png = xy_plot_png(&series, x, y, common.x_label.as_deref(), common.y_label.as_deref(), markers, &style)?;
        Some(block_image(&png, rows, native))
    }

    pub fn pie(res: &ArcState, labels: &[String], values: &[f64], hole: f64, common: &PlotCommonProps) -> Option<String> {
        let (style, rows, native) = image_style(res, common)?;
        let png = pie_png(labels, values, hole, &style)?;
        Some(block_image(&png, rows, native))
    }
}

#[cfg(not(feature = "terminal_graphics"))]
mod images {
    use super::*;

    pub fn xy_plot(_: &ArcState, _: &[TerminalSeries], _: (f64, f64), _: (f64, f64), _: &PlotCommonProps, _: bool) -> Option<String> {
        None
    }

    pub fn pie(_: &ArcState, _: &[String], _: &[f64], _: f64, _: &PlotCommonProps) -> Option<String> {
        None
    }
}
