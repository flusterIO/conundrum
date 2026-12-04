//! Line plots drawn with Braille characters (2×4 dots per character), for the terminal.

use crate::{
    output::text::ansi::{self, AnsiColor},
    parsers::conundrum::rhai::rhai_value_format::format_float,
};

/// One line to draw: its legend label and its points. Undefined points break the line.
pub struct TerminalSeries {
    pub label: Option<String>,
    pub points: Vec<(f64, f64)>,
}

/// The dot bits of a Braille character, by column and row.
const DOT_BITS: [[u32; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

struct Canvas {
    cols: usize,
    rows: usize,
    dots: Vec<u32>,
    colors: Vec<Option<AnsiColor>>,
}

impl Canvas {
    fn new(cols: usize, rows: usize) -> Self {
        Canvas { cols,
                 rows,
                 dots: vec![0; cols * rows],
                 colors: vec![None; cols * rows] }
    }

    fn width(&self) -> i64 {
        (self.cols * 2) as i64
    }

    fn height(&self) -> i64 {
        (self.rows * 4) as i64
    }

    /// Sets the dot at (`x`, `y`), counted from the top left. Dots off the canvas are ignored.
    fn set(&mut self, x: i64, y: i64, color: AnsiColor) {
        if x < 0 || y < 0 || x >= self.width() || y >= self.height() {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        let cell = (y / 4) * self.cols + x / 2;
        self.dots[cell] |= DOT_BITS[x % 2][y % 4];
        self.colors[cell] = Some(color);
    }

    fn line(&mut self, from: (f64, f64), to: (f64, f64), color: AnsiColor) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        // Lines far off the canvas still finish quickly: dots past the edge are dropped.
        let steps = dx.abs().max(dy.abs()).ceil().clamp(1.0, ((self.width() + self.height()) * 2) as f64) as i64;
        for k in 0..=steps {
            let t = k as f64 / steps as f64;
            self.set((from.0 + dx * t).round() as i64, (from.1 + dy * t).round() as i64, color);
        }
    }

    fn row_string(&self, row: usize) -> String {
        (0..self.cols).map(|col| {
                          let cell = row * self.cols + col;
                          let ch = char::from_u32(0x2800 + self.dots[cell]).unwrap_or(' ');
                          match self.colors[cell] {
                              Some(color) => ansi::fg(color, &ch.to_string()),
                              None => ch.to_string(),
                          }
                      })
                      .collect()
    }
}

/// Draws `series` over the ranges `x` and `y` on a `cols` × `rows` character grid, with the y
/// range on the left, the x range underneath and a legend when there is more than one series.
pub fn render_braille_plot(series: &[TerminalSeries], x: (f64, f64), y: (f64, f64), cols: usize, rows: usize) -> String {
    let mut canvas = Canvas::new(cols.max(8), rows.max(2));
    let (w, h) = ((canvas.width() - 1) as f64, (canvas.height() - 1) as f64);
    let to_dot = |px: f64, py: f64| ((px - x.0) / (x.1 - x.0) * w, (y.1 - py) / (y.1 - y.0) * h);

    for (i, s) in series.iter().enumerate() {
        let color = AnsiColor::SERIES[i % AnsiColor::SERIES.len()];
        let mut previous: Option<(f64, f64)> = None;
        for &(px, py) in &s.points {
            if !px.is_finite() || !py.is_finite() {
                previous = None;
                continue;
            }
            let point = to_dot(px, py);
            match previous {
                // A jump taller than the plot is an asymptote: don't join it.
                Some(p) if (point.1 - p.1).abs() <= h => canvas.line(p, point, color),
                _ => canvas.set(point.0.round() as i64, point.1.round() as i64, color),
            }
            previous = Some(point);
        }
    }

    let (top, bottom) = (format_float(y.1), format_float(y.0));
    let label_width = top.chars().count().max(bottom.chars().count());
    let mut lines = Vec::new();
    for row in 0..canvas.rows {
        let label = if row == 0 {
            top.as_str()
        } else if row == canvas.rows - 1 {
            bottom.as_str()
        } else {
            ""
        };
        let axis = if label.is_empty() { "│" } else { "┤" };
        lines.push(format!("{} {}{}",
                           ansi::dim(&format!("{:>width$}", label, width = label_width)),
                           ansi::dim(axis),
                           canvas.row_string(row)));
    }
    lines.push(format!("{} {}", " ".repeat(label_width), ansi::dim(&format!("└{}", "─".repeat(canvas.cols)))));
    let (left, right) = (format_float(x.0), format_float(x.1));
    let gap = (canvas.cols + 1).saturating_sub(left.chars().count() + right.chars().count()).max(1);
    lines.push(ansi::dim(&format!("{} {}{}{}", " ".repeat(label_width), left, " ".repeat(gap), right)));

    if series.len() > 1 || series.iter().any(|s| s.label.is_some()) {
        let legend: Vec<String> = series.iter()
                                        .enumerate()
                                        .map(|(i, s)| {
                                            let color = AnsiColor::SERIES[i % AnsiColor::SERIES.len()];
                                            let label = s.label.clone().unwrap_or_else(|| format!("series {}", i + 1));
                                            format!("{} {}", ansi::fg(color, "━━"), label)
                                        })
                                        .collect();
        lines.push(format!("{} {}", " ".repeat(label_width), legend.join("   ")));
    }
    lines.join("\n")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_a_line_across_the_plot() {
        let series = vec![TerminalSeries { label: None,
                                      points: (0..=10).map(|i| (i as f64, i as f64)).collect() }];
        let out = render_braille_plot(&series, (0.0, 10.0), (0.0, 10.0), 10, 4);
        let plain = ansi::strip(&out);
        // A rising line has dots in the bottom-left and top-right cells.
        let rows: Vec<&str> = plain.lines().collect();
        assert!(rows[0].trim_end().ends_with(|c: char| c != '\u{2800}' && c != '┤'));
        assert!(plain.contains("10"));
        assert!(plain.contains('└'));
    }
}
