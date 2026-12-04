//! Draws line plots as standalone SVG, so plots render the same in every webview without JS.

use crate::parsers::conundrum::rhai::{logic_block::escape_html, rhai_value_format::format_float};

const WIDTH: f64 = 640.0;

/// Fallback line colors, used when the page doesn't define `--chart-N`.
const FALLBACK_COLORS: [&str; 8] =
    ["#2563eb", "#dc2626", "#16a34a", "#d97706", "#9333ea", "#0891b2", "#db2777", "#65a30d"];

pub struct SvgSeries {
    pub label: Option<String>,
    pub points: Vec<(f64, f64)>,
}

pub struct SvgPlotSpec {
    pub id: String,
    pub series: Vec<SvgSeries>,
    /// Fixed x range (function plots); `None` fits the data (parametric plots).
    pub x_range: Option<(f64, f64)>,
    pub y_min: Option<f64>,
    pub y_max: Option<f64>,
    pub title: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub height: f64,
    pub grid: bool,
}

pub fn render_plot_svg(spec: &SvgPlotSpec) -> String {
    let finite: Vec<(f64, f64)> = spec.series
                                      .iter()
                                      .flat_map(|s| s.points.iter().copied())
                                      .filter(|(x, y)| x.is_finite() && y.is_finite())
                                      .collect();
    if finite.is_empty() {
        return String::from(
            r#"<div class="cdrm-plot-error not-prose text-sm text-destructive my-4">This plot has no points to draw: every value was undefined.</div>"#,
        );
    }

    let ((x0, x1), (y0, y1)) = axis_ranges(&finite, spec.x_range, spec.y_min, spec.y_max);

    let height = spec.height.clamp(160.0, 900.0);
    let left = if spec.y_label.is_some() { 64.0 } else { 52.0 };
    let right = 16.0;
    let top = if spec.title.is_some() { 36.0 } else { 16.0 };
    let bottom = if spec.x_label.is_some() { 48.0 } else { 32.0 };
    let plot_w = WIDTH - left - right;
    let plot_h = height - top - bottom;
    let sx = |x: f64| left + (x - x0) / (x1 - x0) * plot_w;
    let sy = |y: f64| top + (y1 - y) / (y1 - y0) * plot_h;
    let clip = format!("{}-clip", spec.id);

    let mut svg = format!(
        r#"<figure class="cdrm-plot not-prose my-6 w-full"><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="100%" role="img" aria-label="{aria}" style="max-width: 100%; height: auto; overflow: visible; font-family: inherit;">"#,
        w = WIDTH,
        h = height,
        aria = escape_html(spec.title.as_deref().unwrap_or("Plot"))
    );
    svg += &format!(r#"<defs><clipPath id="{clip}"><rect x="{left}" y="{top}" width="{plot_w}" height="{plot_h}"/></clipPath></defs>"#);

    // Grid and tick labels.
    let x_ticks = nice_ticks(x0, x1, 7);
    let y_ticks = nice_ticks(y0, y1, 6);
    for &t in &x_ticks {
        let x = sx(t);
        if spec.grid {
            svg += &format!(r#"<line x1="{x:.2}" y1="{top}" x2="{x:.2}" y2="{b:.2}" stroke="currentColor" stroke-opacity="0.1"/>"#, b = top + plot_h);
        }
        svg += &format!(
            r#"<text x="{x:.2}" y="{y:.2}" text-anchor="middle" font-size="11" fill="currentColor" fill-opacity="0.7">{label}</text>"#,
            y = top + plot_h + 16.0,
            label = escape_html(&format_float(t))
        );
    }
    for &t in &y_ticks {
        let y = sy(t);
        if spec.grid {
            svg += &format!(r#"<line x1="{left}" y1="{y:.2}" x2="{r:.2}" y2="{y:.2}" stroke="currentColor" stroke-opacity="0.1"/>"#, r = left + plot_w);
        }
        svg += &format!(
            r#"<text x="{x:.2}" y="{ty:.2}" text-anchor="end" font-size="11" fill="currentColor" fill-opacity="0.7">{label}</text>"#,
            x = left - 6.0,
            ty = y + 4.0,
            label = escape_html(&format_float(t))
        );
    }

    // Axes through zero when zero is in range, otherwise the frame edges.
    let axis_y = if y0 <= 0.0 && 0.0 <= y1 { sy(0.0) } else { top + plot_h };
    let axis_x = if x0 <= 0.0 && 0.0 <= x1 { sx(0.0) } else { left };
    svg += &format!(r#"<line x1="{left}" y1="{axis_y:.2}" x2="{r:.2}" y2="{axis_y:.2}" stroke="currentColor" stroke-opacity="0.45"/>"#, r = left + plot_w);
    svg += &format!(r#"<line x1="{axis_x:.2}" y1="{top}" x2="{axis_x:.2}" y2="{b:.2}" stroke="currentColor" stroke-opacity="0.45"/>"#, b = top + plot_h);

    // Lines.
    for (index, series) in spec.series.iter().enumerate() {
        let color = format!("var(--chart-{}, {})", index + 1, FALLBACK_COLORS[index % FALLBACK_COLORS.len()]);
        let path = series_path(&series.points, &sx, &sy, plot_h);
        if !path.is_empty() {
            svg += &format!(
                r#"<path d="{path}" fill="none" stroke="{color}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" clip-path="url(#{clip})"/>"#
            );
        }
    }

    // Labels.
    if let Some(title) = &spec.title {
        svg += &format!(
            r#"<text x="{x:.2}" y="22" text-anchor="middle" font-size="14" font-weight="600" fill="currentColor">{t}</text>"#,
            x = left + plot_w / 2.0,
            t = escape_html(title)
        );
    }
    if let Some(label) = &spec.x_label {
        svg += &format!(
            r#"<text x="{x:.2}" y="{y:.2}" text-anchor="middle" font-size="12" fill="currentColor" fill-opacity="0.85">{t}</text>"#,
            x = left + plot_w / 2.0,
            y = height - 10.0,
            t = escape_html(label)
        );
    }
    if let Some(label) = &spec.y_label {
        let cy = top + plot_h / 2.0;
        svg += &format!(
            r#"<text x="14" y="{cy:.2}" text-anchor="middle" font-size="12" fill="currentColor" fill-opacity="0.85" transform="rotate(-90 14 {cy:.2})">{t}</text>"#,
            t = escape_html(label)
        );
    }

    // Legend, when any series is labelled.
    if spec.series.iter().any(|s| s.label.is_some()) {
        let mut y = top + 14.0;
        for (index, series) in spec.series.iter().enumerate() {
            let label = series.label.clone().unwrap_or_else(|| format!("Series {}", index + 1));
            let color = format!("var(--chart-{}, {})", index + 1, FALLBACK_COLORS[index % FALLBACK_COLORS.len()]);
            let x = left + plot_w - 8.0;
            svg += &format!(
                r#"<line x1="{x1:.2}" y1="{ly:.2}" x2="{x2:.2}" y2="{ly:.2}" stroke="{color}" stroke-width="2.5"/><text x="{tx:.2}" y="{ty:.2}" text-anchor="end" font-size="11" fill="currentColor">{t}</text>"#,
                x1 = x - 16.0,
                x2 = x,
                ly = y - 4.0,
                tx = x - 22.0,
                ty = y,
                t = escape_html(&label)
            );
            y += 16.0;
        }
    }

    svg += "</svg></figure>";
    svg
}

/// An SVG path through the points, broken at undefined values and at jumps that are almost
/// certainly asymptotes (a jump of more than the plot's height between neighbours).
fn series_path(points: &[(f64, f64)], sx: &dyn Fn(f64) -> f64, sy: &dyn Fn(f64) -> f64, plot_h: f64) -> String {
    let mut path = String::new();
    let mut previous: Option<(f64, f64)> = None;
    for &(x, y) in points {
        if !x.is_finite() || !y.is_finite() {
            previous = None;
            continue;
        }
        let (px, py) = (sx(x), sy(y));
        // Keep far off-screen values from producing huge coordinates.
        let py = py.clamp(-plot_h * 4.0, plot_h * 5.0);
        match previous {
            Some((_, prev_y)) if (py - prev_y).abs() <= plot_h * 1.2 => path += &format!("L{:.2} {:.2}", px, py),
            _ => path += &format!("M{:.2} {:.2}", px, py),
        }
        previous = Some((px, py));
    }
    path
}

/// The x and y ranges to draw: the fixed x range or the data's, and the data's y range unless
/// `y_min`/`y_max` pin it. `finite` must hold only finite points, at least one.
pub fn axis_ranges(finite: &[(f64, f64)],
                   x_range: Option<(f64, f64)>,
                   y_min: Option<f64>,
                   y_max: Option<f64>)
                   -> ((f64, f64), (f64, f64)) {
    let x = x_range.unwrap_or_else(|| padded(min_of(finite.iter().map(|p| p.0)), max_of(finite.iter().map(|p| p.0))));
    let (auto_y0, auto_y1) = robust_y_range(finite);
    let (y0, y1) = padded(y_min.unwrap_or(auto_y0), y_max.unwrap_or(auto_y1));
    (x, (y_min.unwrap_or(y0), y_max.unwrap_or(y1)))
}

/// The y range of the data, ignoring the extreme 1% at each end so a single asymptote doesn't
/// flatten everything else.
fn robust_y_range(points: &[(f64, f64)]) -> (f64, f64) {
    let mut ys: Vec<f64> = points.iter().map(|p| p.1).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = ys.len();
    if n < 50 {
        return (ys[0], ys[n - 1]);
    }
    let cut = n / 100;
    (ys[cut], ys[n - 1 - cut])
}

fn padded(min: f64, max: f64) -> (f64, f64) {
    if !min.is_finite() || !max.is_finite() {
        return (-1.0, 1.0);
    }
    if (max - min).abs() < f64::EPSILON * 16.0 {
        let pad = if min.abs() > 0.0 { min.abs() * 0.1 } else { 1.0 };
        return (min - pad, max + pad);
    }
    let pad = (max - min) * 0.05;
    (min - pad, max + pad)
}

fn min_of(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::INFINITY, f64::min)
}

fn max_of(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::NEG_INFINITY, f64::max)
}

/// Round-numbered ticks (1, 2 or 5 × 10ⁿ apart) covering `min..=max`.
pub fn nice_ticks(min: f64, max: f64, target: usize) -> Vec<f64> {
    if !(max > min) {
        return vec![min];
    }
    let raw_step = (max - min) / target.max(2) as f64;
    let magnitude = 10f64.powf(raw_step.log10().floor());
    let residual = raw_step / magnitude;
    let step = magnitude * if residual >= 5.0 { 10.0 } else if residual >= 2.0 { 5.0 } else if residual >= 1.0 { 2.0 } else { 1.0 };
    let first = (min / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut t = first;
    while t <= max + step * 1e-9 && ticks.len() < 50 {
        // Snap values like 0.30000000000000004 and -0.0.
        let snapped = (t / step).round() * step;
        ticks.push(if snapped.abs() < step * 1e-9 { 0.0 } else { snapped });
        t += step;
    }
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_round_ticks() {
        assert_eq!(nice_ticks(-10.0, 10.0, 5), vec![-10.0, -5.0, 0.0, 5.0, 10.0]);
    }

    #[test]
    fn breaks_lines_at_asymptotes() {
        let points = vec![(0.0, 1.0), (1.0, 1000.0), (2.0, -1000.0), (3.0, 1.0)];
        let path = series_path(&points, &|x| x * 10.0, &|y| y, 100.0);
        assert_eq!(path.matches('M').count(), 3);
    }

    #[test]
    fn renders_an_svg() {
        let spec = SvgPlotSpec { id: "p".into(),
                                 series: vec![SvgSeries { label: Some("y = x".into()),
                                                          points: vec![(0.0, 0.0), (1.0, 1.0)] }],
                                 x_range: Some((0.0, 1.0)),
                                 y_min: None,
                                 y_max: None,
                                 title: Some("Line".into()),
                                 x_label: None,
                                 y_label: None,
                                 height: 320.0,
                                 grid: true };
        let svg = render_plot_svg(&spec);
        assert!(svg.contains("<svg") && svg.contains("<path"));
    }
}
