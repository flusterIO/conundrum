//! 2D charts drawn for paper, from the same figure the app gives Plotly.
//!
//! This works out where everything goes, as fractions of the plot, and `cdrm-chart` in
//! `conundrum.typ` draws it: in black and grays, with a dash or marker for each series, so a chart
//! reads the same when it's printed without color.

use serde_json::Value;

use crate::{
    lang::lib::ui::components::academic::plotting::plot_core::{
        plot_common_props::{PlotAxisMode, PlotCommonProps},
        plotly_plot::PlotFigure,
    },
    output::typst::escape::{array, content, optional_content, string, text},
    parsers::conundrum::rhai::rhai_value_format::format_float,
};

/// The plot area, in centimeters, unless its height or axis scale says otherwise.
const WIDTH: f64 = 11.0;
/// How wide the app's plots usually are, to turn their height in pixels into a shape.
const APP_WIDTH: f64 = 640.0;
/// The smallest slice of a pie, as a share of it, with room for a label beside it.
const LABELED_SLICE: f64 = 0.04;
const MAX_LABELS: usize = 12;

/// The chart as a Typst expression, or `None` for a kind that can't be drawn.
pub fn chart(figure: &PlotFigure, common: &PlotCommonProps) -> Option<String> {
    let kind = |t: &Value| t.get("type").and_then(Value::as_str).map(str::to_string);
    match kind(figure.traces.first()?)?.as_str() {
        "pie" => pie(&figure.traces[0]),
        "bar" | "scatter" if is_arrows(&figure.traces[0]) => {
            // On paper every arrow is black, so the bands of color and their scale are left out.
            let traces = figure.traces.iter().filter(|trace| is_arrows(trace)).cloned().collect();
            xy_chart(&PlotFigure { traces,
                                   layout: figure.layout.clone() },
                     common)
        }
        "bar" | "scatter" => xy_chart(figure, common),
        _ => None,
    }
}

fn is_arrows(trace: &Value) -> bool {
    trace.get("cdrmArrows").is_some()
}

// MARK: Axes

/// An axis's values: numbers, or labels one after the other.
struct Axis {
    labels: Option<Vec<String>>,
    log: bool,
    min: f64,
    max: f64,
}

impl Axis {
    fn new(traces: &[Value], key: &str, log: bool) -> Self {
        let mut labels: Vec<String> = Vec::new();
        for value in traces.iter().filter_map(|t| t.get(key)?.as_array()).flatten() {
            if let Some(label) = value.as_str() {
                if !labels.iter().any(|l| l == label) {
                    labels.push(label.to_string());
                }
            }
        }
        let labels = (!labels.is_empty()).then_some(labels);
        Self { log: log && labels.is_none(),
               labels,
               min: f64::INFINITY,
               max: f64::NEG_INFINITY }
    }

    /// The value on the axis's own scale. `None` for a gap in the data.
    fn read(&self, value: &Value) -> Option<f64> {
        match (&self.labels, value) {
            (Some(labels), Value::String(s)) => labels.iter().position(|l| l == s).map(|i| i as f64),
            (_, value) => self.scale(value.as_f64()?),
        }
    }

    fn scale(&self, value: f64) -> Option<f64> {
        let value = if self.log { value.log10() } else { value };
        value.is_finite().then_some(value)
    }

    fn include(&mut self, value: f64) {
        self.min = self.min.min(value);
        self.max = self.max.max(value);
    }

    /// Leaves some room around the data, then applies the range the plot set.
    fn finish(&mut self, range: Option<&Value>, margin: f64, from_zero: bool) {
        if !self.min.is_finite() {
            (self.min, self.max) = (0.0, 1.0);
        }
        if self.labels.is_some() {
            (self.min, self.max) = (self.min.min(0.0) - 0.5, self.max + 0.5);
        } else {
            if self.min == self.max {
                (self.min, self.max) = (self.min - 0.5, self.max + 0.5);
            }
            let room = (self.max - self.min) * margin;
            let (at_floor, at_ceiling) = (from_zero && self.min == 0.0, from_zero && self.max == 0.0);
            self.min -= if at_floor { 0.0 } else { room };
            self.max += if at_ceiling { 0.0 } else { room };
        }
        let fixed = |i: usize| self.scale(range?.get(i)?.as_f64()?);
        let (min, max) = (fixed(0).unwrap_or(self.min), fixed(1).unwrap_or(self.max));
        if min < max {
            (self.min, self.max) = (min, max);
        }
    }

    /// Where a scaled value is along the axis, from 0 to 1.
    fn place(&self, value: f64) -> f64 {
        (value - self.min) / (self.max - self.min)
    }

    fn ticks(&self) -> Vec<(f64, String)> {
        if let Some(labels) = &self.labels {
            let every = labels.len().div_ceil(MAX_LABELS);
            return labels.iter().enumerate().step_by(every).map(|(i, l)| (self.place(i as f64), l.clone())).collect();
        }
        let span = self.max - self.min;
        if self.log && span >= 1.0 {
            let (first, last) = (self.min.ceil() as i32, self.max.floor() as i32);
            let every = ((last - first + 1).max(1) as usize).div_ceil(8);
            return (first..=last).step_by(every)
                                 .map(|p| (self.place(p as f64), format_float(10f64.powi(p))))
                                 .collect();
        }
        // 1, 2 or 5 times a power of ten, for about five ticks.
        let rough = span / 5.0;
        let power = 10f64.powf(rough.log10().floor());
        let step = power
                   * match rough / power {
                       r if r < 1.5 => 1.0,
                       r if r < 3.5 => 2.0,
                       r if r < 7.5 => 5.0,
                       _ => 10.0,
                   };
        let decimals = (-step.log10().floor()).max(0.0) as usize;
        let (first, last) = ((self.min / step - 1e-9).ceil() as i64, (self.max / step + 1e-9).floor() as i64);
        (first..=last).map(|i| {
                          let value = i as f64 * step;
                          let label = if self.log {
                              format_float((10f64.powf(value) * 1e4).round() / 1e4)
                          } else if value.abs() >= 1e6 || (value != 0.0 && step < 1e-4) {
                              format!("{value:.1e}")
                          } else {
                              format!("{value:.decimals$}")
                          };
                          (self.place(value), label.replace('-', "−"))
                      })
                      .collect()
    }
}

// MARK: Lines, points and bars

fn number(n: f64) -> String {
    // Far enough out to be clipped, near enough for Typst to measure.
    format!("{:.4}", n.clamp(-20.0, 20.0))
}

fn points(points: &[(f64, f64)]) -> String {
    array(points.iter().map(|(x, y)| format!("({}, {})", number(*x), number(*y))))
}

fn xy_chart(figure: &PlotFigure, common: &PlotCommonProps) -> Option<String> {
    let traces = &figure.traces;
    let text_of = |t: &Value, key: &str| t.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let bars = text_of(&traces[0], "type") == "bar";
    let horizontal = text_of(&traces[0], "orientation") == "h";
    let stacked = figure.layout.get("barmode").and_then(Value::as_str) == Some("stack");
    let (mut x, mut y) = (Axis::new(traces, "x", common.log_x), Axis::new(traces, "y", common.log_y));

    // Each series as runs of points, split where a value is missing.
    let mut series: Vec<Vec<Vec<(f64, f64)>>> = Vec::new();
    // The points of each series that aren't missing: which they are, and their values.
    let mut present: Vec<Vec<(usize, (f64, f64))>> = Vec::new();
    for trace in traces {
        let (xs, ys) = (trace.get("x")?.as_array()?, trace.get("y")?.as_array()?);
        let mut runs = vec![Vec::new()];
        let mut found = Vec::new();
        for (n, (vx, vy)) in xs.iter().zip(ys).enumerate() {
            match (x.read(vx), y.read(vy)) {
                (Some(px), Some(py)) => {
                    runs.last_mut()?.push((px, py));
                    found.push((n, (px, py)));
                }
                _ if runs.last()?.is_empty() => {}
                _ => runs.push(Vec::new()),
            }
        }
        if trace.pointer("/line/shape").and_then(Value::as_str) == Some("spline") {
            runs = runs.iter().map(|run| smooth(run)).collect();
        }
        runs.iter().flatten().for_each(|(px, py)| {
                                 x.include(*px);
                                 y.include(*py);
                             });
        series.push(runs);
        present.push(found);
    }

    let mut shapes: Vec<String> = Vec::new();
    let range = |axis: &str| figure.layout.pointer(&format!("/{axis}/range"));
    if bars {
        let rectangles = bar_rectangles(&series, horizontal, stacked);
        for (_, a, b) in &rectangles {
            for (px, py) in [a, b] {
                x.include(*px);
                y.include(*py);
            }
        }
        // Each bar's error goes from its tip, along its middle.
        let mut at: Vec<usize> = vec![0; traces.len()];
        let mut errors: Vec<(usize, (f64, f64), (f64, f64))> = Vec::new();
        for (i, (x0, y0), (x1, y1)) in &rectangles {
            let n = present[*i].get(at[*i]).map(|(n, _)| *n);
            at[*i] += 1;
            let tip = if horizontal { (*x1, (y0 + y1) / 2.0) } else { ((x0 + x1) / 2.0, *y1) };
            errors.extend(n.into_iter().flat_map(|n| error_lines(&traces[*i], n, tip, &x, &y)).map(|(a, b)| (*i, a, b)));
        }
        include_errors(&errors, &mut x, &mut y);
        x.finish(range("xaxis"), if horizontal { 0.05 } else { 0.02 }, horizontal);
        y.finish(range("yaxis"), if horizontal { 0.02 } else { 0.05 }, !horizontal);
        for (i, (x0, y0), (x1, y1)) in rectangles {
            shapes.push(format!("(\"bar\", {i}, {})", points(&[(x.place(x0), y.place(y0)), (x.place(x1), y.place(y1))])));
        }
        shapes.extend(error_shapes(&errors, &x, &y));
    } else {
        let errors: Vec<(usize, (f64, f64), (f64, f64))> =
            traces.iter()
                  .zip(&present)
                  .enumerate()
                  .flat_map(|(i, (trace, found))| {
                      found.iter()
                           .flat_map(|(n, point)| error_lines(trace, *n, *point, &x, &y))
                           .map(|(a, b)| (i, a, b))
                           .collect::<Vec<_>>()
                  })
                  .collect();
        include_errors(&errors, &mut x, &mut y);
        let area = traces.iter().any(|t| t.get("fill").is_some());
        if area && !y.log {
            y.include(0.0);
        }
        x.finish(range("xaxis"), 0.03, false);
        y.finish(range("yaxis"), 0.05, area);
        shapes.extend(error_shapes(&errors, &x, &y));
        for (i, (trace, runs)) in traces.iter().zip(&series).enumerate() {
            let mode = text_of(trace, "mode");
            let placed: Vec<Vec<(f64, f64)>> =
                runs.iter().map(|run| run.iter().map(|(px, py)| (x.place(*px), y.place(*py))).collect()).collect();
            if is_arrows(trace) {
                shapes.extend(placed.iter().filter(|run| run.len() > 1).map(|run| format!("(\"arrow\", 0, {})", points(run))));
                continue;
            }
            for run in placed.iter().filter(|run| run.len() > 1) {
                if trace.get("fill").is_some() {
                    let floor = if y.log { 0.0 } else { y.place(0.0) };
                    let mut outline = run.clone();
                    outline.push((run[run.len() - 1].0, floor));
                    outline.push((run[0].0, floor));
                    shapes.push(format!("(\"area\", {i}, {})", points(&outline)));
                }
                if mode.contains("lines") {
                    shapes.push(format!("(\"line\", {i}, {})", points(run)));
                }
            }
            // A lone point has no line to show it.
            let marked: Vec<(f64, f64)> =
                placed.into_iter().filter(|run| mode.contains("markers") || run.len() == 1).flatten().collect();
            if !marked.is_empty() {
                shapes.push(format!("(\"points\", {i}, {})", points(&marked)));
            }
        }
    }

    let named = common.legend.unwrap_or(traces.len() > 1) && !is_arrows(&traces[0]);
    let legend = traces.iter().enumerate().filter(|_| named).map(|(i, trace)| {
                                                               let name = trace.get("name").and_then(Value::as_str);
                                                               let name = name.map(String::from)
                                                                              .unwrap_or_else(|| format!("Series {}", i + 1));
                                                               let kind = if bars {
                                                                   "bar"
                                                               } else if text_of(trace, "mode").contains("lines") {
                                                                   "line"
                                                               } else {
                                                                   "points"
                                                               };
                                                               format!("({}, {i}, {})", string(kind), content(&text(&name)))
                                                           });
    let (width, height) = size(common, &x, &y);
    let ticks = |axis: &Axis| {
        array(axis.ticks()
                  .into_iter()
                  .filter(|(at, _)| (-1e-6..=1.0 + 1e-6).contains(at))
                  .map(|(at, label)| format!("({}, {})", number(at), string(&label))))
    };
    let label = |label: &Option<String>| optional_content(label.as_deref().map(text).as_deref());
    Some(format!("cdrm-chart(width: {width:.2}cm, height: {height:.2}cm, x-ticks: {}, y-ticks: {}, x-label: {}, y-label: {}, grid-lines: {}, legend: {}, {})",
                 ticks(&x),
                 ticks(&y),
                 label(&common.x_label),
                 label(&common.y_label),
                 common.grid,
                 array(legend),
                 array(shapes)))
}

// MARK: Error bars

/// The error bars of a trace's `n`th point, which is drawn at `at`, as lines on the axes' scales.
fn error_lines(trace: &Value, n: usize, at: (f64, f64), x: &Axis, y: &Axis) -> Vec<((f64, f64), (f64, f64))> {
    let ends = |key: &str, axis: &Axis, middle: f64| -> Option<(f64, f64)> {
        let error = trace.get(key)?;
        let side = |each: &str, same: &str| error.get(each).and_then(|v| v.get(n)?.as_f64()).or_else(|| error.get(same)?.as_f64());
        let two_sided = error.get("arrayminus").or_else(|| error.get("valueminus")).is_some();
        // A missing side isn't drawn, and nothing is when both are missing, as on the page.
        let (plus, minus) = match (side("array", "value"), side("arrayminus", "valueminus")) {
            (None, None) => return None,
            (plus, minus) if two_sided => (plus.unwrap_or(0.0), minus.unwrap_or(0.0)),
            (plus, _) => (plus?, plus?),
        };
        let value = if axis.log { 10f64.powf(middle) } else { middle };
        // On a log axis, a bar that reaches zero has nowhere to end.
        Some((axis.scale(value - minus).unwrap_or(middle), axis.scale(value + plus).unwrap_or(middle)))
    };
    let mut lines = Vec::new();
    if let Some((low, high)) = ends("error_x", x, at.0) {
        lines.push(((low, at.1), (high, at.1)));
    }
    if let Some((low, high)) = ends("error_y", y, at.1) {
        lines.push(((at.0, low), (at.0, high)));
    }
    lines
}

fn include_errors(errors: &[(usize, (f64, f64), (f64, f64))], x: &mut Axis, y: &mut Axis) {
    for (_, a, b) in errors {
        for (px, py) in [a, b] {
            x.include(*px);
            y.include(*py);
        }
    }
}

fn error_shapes(errors: &[(usize, (f64, f64), (f64, f64))], x: &Axis, y: &Axis) -> Vec<String> {
    errors.iter()
          .map(|(i, a, b)| format!("(\"error\", {i}, {})", points(&[(x.place(a.0), y.place(a.1)), (x.place(b.0), y.place(b.1))])))
          .collect()
}

fn size(common: &PlotCommonProps, x: &Axis, y: &Axis) -> (f64, f64) {
    if common.axis_scale.mode == PlotAxisMode::Ratio && !x.log && !y.log {
        let ratio = (y.max - y.min) * common.axis_scale.y / (x.max - x.min);
        let height = WIDTH * ratio;
        return if height > WIDTH { (WIDTH / ratio, WIDTH) } else { (WIDTH, height.max(1.0)) };
    }
    (WIDTH, (WIDTH * common.height / APP_WIDTH).clamp(4.0, 14.0))
}

/// Each bar's series and two opposite corners.
fn bar_rectangles(series: &[Vec<Vec<(f64, f64)>>],
                  horizontal: bool,
                  stacked: bool)
                  -> Vec<(usize, (f64, f64), (f64, f64))> {
    let flip = |(a, b): (f64, f64)| if horizontal { (b, a) } else { (a, b) };
    // As (position along the axis, length), whichever way the bars point.
    let bars: Vec<Vec<(f64, f64)>> =
        series.iter().map(|runs| runs.iter().flatten().map(|p| flip(*p)).collect()).collect();
    let mut positions: Vec<f64> = bars.iter().flatten().map(|b| b.0).collect();
    positions.sort_by(f64::total_cmp);
    positions.dedup();
    let gap = positions.windows(2).map(|w| w[1] - w[0]).fold(f64::INFINITY, f64::min);
    let group = 0.8 * if gap.is_finite() { gap } else { 1.0 };
    let width = if stacked { group } else { group / bars.len() as f64 };

    let mut stacks: Vec<(f64, f64)> = vec![(0.0, 0.0); positions.len()];
    let mut out = Vec::new();
    for (i, bars) in bars.iter().enumerate() {
        for (at, length) in bars {
            let start = at - group / 2.0 + if stacked { 0.0 } else { width * i as f64 };
            let base = match positions.iter().position(|p| p == at) {
                Some(p) if stacked => {
                    // Negative values stack downwards, apart from the positive ones.
                    let stack = if *length < 0.0 { &mut stacks[p].1 } else { &mut stacks[p].0 };
                    let base = *stack;
                    *stack += length;
                    base
                }
                _ => 0.0,
            };
            out.push((i, flip((start, base)), flip((start + width, base + length))));
        }
    }
    out
}

/// A curve through every point (Catmull-Rom), as short lines.
fn smooth(run: &[(f64, f64)]) -> Vec<(f64, f64)> {
    const STEPS: usize = 12;
    // Points this close together already look smooth.
    if run.len() < 3 || run.len() > 200 {
        return run.to_vec();
    }
    let mut out = Vec::with_capacity(run.len() * STEPS);
    for i in 0..run.len() - 1 {
        let (p1, p2) = (run[i], run[i + 1]);
        let (p0, p3) = (run[i.saturating_sub(1)], run[(i + 2).min(run.len() - 1)]);
        for step in 0..STEPS {
            let t = step as f64 / STEPS as f64;
            let at = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                       + (c - a) * t
                       + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                       + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((at(p0.0, p1.0, p2.0, p3.0), at(p0.1, p1.1, p2.1, p3.1)));
        }
    }
    out.push(run[run.len() - 1]);
    out
}

// MARK: Pies

fn pie(trace: &Value) -> Option<String> {
    let labels = trace.get("labels")?.as_array()?;
    let values: Vec<f64> =
        trace.get("values")?.as_array()?.iter().map(|v| v.as_f64().unwrap_or(0.0).max(0.0)).collect();
    let total: f64 = values.iter().sum();
    if total <= 0.0 {
        return None;
    }
    let hole = trace.get("hole").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 0.95);
    let (mut slices, mut small, mut start) = (Vec::new(), Vec::new(), 0.0);
    for (label, value) in labels.iter().zip(&values) {
        let share = value / total;
        let name = label.as_str().map(String::from).unwrap_or_else(|| label.to_string());
        let name = format!("{name} ({}%)", format_float((share * 1000.0).round() / 10.0));
        let labeled = share >= LABELED_SLICE;
        if !labeled {
            small.push(name.clone());
        }
        // Clockwise from the top, as fractions of a turn.
        slices.push(format!("({start:.5}, {:.5}, {})",
                            start + share,
                            if labeled { content(&text(&name)) } else { String::from("none") }));
        start += share;
    }
    let small = (!small.is_empty()).then(|| text(&format!("Smaller slices, clockwise: {}.", small.join(", "))));
    Some(format!("cdrm-pie(hole: {hole:.3}, note: {}, {})", optional_content(small.as_deref()), array(slices)))
}
