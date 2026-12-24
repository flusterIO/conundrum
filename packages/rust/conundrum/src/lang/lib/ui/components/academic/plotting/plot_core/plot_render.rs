use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::{
    lang::{
        lib::ui::components::academic::{
            figure_reference::figure_caption::{figure_caption_html, figure_caption_text},
            plotting::plot_core::{
                plot_cache::{cached_plot_data, plot_cache_key},
                plot_common_props::{PlotAxisMode, PlotAxisScale},
                plotly_plot::{PlotFigure, PlotlyPlot},
            },
        },
        runtime::{
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::ConundrumModalResult,
                parse_state::{ConundrumModifier, ParseState},
            },
            traits::conundrum_input::ArcState,
        },
    },
    parsers::conundrum::rhai::rhai_value_format::{escape_html, format_float},
};

/// The plot's figure: from the cache when its data hasn't changed, built otherwise. A problem
/// (a Rhai error in an arrow function, a missing dataset, …) is also added to the note's warnings,
/// on every render, cached or not.
pub fn plot_figure<P: PlotlyPlot>(plot: &P, res: &ArcState) -> Result<Arc<PlotFigure>, String> {
    let key = plot_cache_key(res, plot.plot_name(), &plot.data_key(), plot.common().dataset.as_deref());
    let figure = cached_plot_data(key, || plot.build_figure(res));
    if let Err(problem) = &figure {
        report_plot_problem(plot, res, problem);
    }
    figure
}

/// The first problem with the plot's properties, its own or the shared ones.
pub fn plot_problem<P: PlotlyPlot>(plot: &P) -> Option<&str> {
    // Only 3D plots have a camera, so a bad one means nothing elsewhere.
    plot.prop_error().or_else(|| plot.common().error.as_deref().filter(|_| plot.is_3d()))
}

/// The plot's property error, if any, also added to the note's warnings.
fn reported_prop_error<'p, P: PlotlyPlot>(plot: &'p P, res: &ArcState) -> Option<&'p str> {
    let problem = plot_problem(plot)?;
    report_plot_problem(plot, res, problem);
    Some(problem)
}

/// Adds a plot's problem to the note's warnings (`MdxParsingResult::warnings`), which the app
/// lists, the way `Logic` blocks report theirs. Reported once however many outputs render it.
fn report_plot_problem<P: PlotlyPlot>(plot: &P, res: &ArcState, problem: &str) {
    let mut warning = ConundrumError::from_msg_and_details(plot.plot_name(), problem);
    warning.purpose = Some(ConundrumErrorPurpose::SyntaxError);
    ParseState::report_warning(res, warning);
}

/// Merges `patch` into `base`, recursing into objects.
pub fn merge_json(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(base), Value::Object(patch)) => {
            for (k, v) in patch {
                merge_json(base.entry(k.clone()).or_insert(Value::Null), v);
            }
        }
        (base, patch) => *base = patch.clone(),
    }
}

fn axis(title: &Option<String>, grid: bool, log: bool) -> Value {
    let mut axis = Map::new();
    if let Some(t) = title {
        axis.insert("title".into(), json!({ "text": t }));
    }
    axis.insert("showgrid".into(), json!(grid));
    axis.insert("zeroline".into(), json!(false));
    axis.insert("automargin".into(), json!(true));
    if log {
        axis.insert("type".into(), json!("log"));
    }
    Value::Object(axis)
}

/// Every finite number in a trace's `key` (`x`, `y` or `z`), however deeply nested, so a surface's
/// rows of heights count too. With `log`, only positive values, as their logarithms.
fn trace_values(traces: &[Value], key: &str, log: bool) -> Vec<f64> {
    fn collect(value: &Value, out: &mut Vec<f64>) {
        match value {
            Value::Number(n) => out.extend(n.as_f64()),
            Value::Array(items) => items.iter().for_each(|v| collect(v, out)),
            _ => {}
        }
    }
    let mut values = Vec::new();
    for trace in traces {
        if let Some(v) = trace.get(key) {
            collect(v, &mut values);
        }
    }
    values.into_iter()
          .filter(|v| v.is_finite() && (!log || *v > 0.0))
          .map(|v| if log { v.log10() } else { v })
          .collect()
}

/// How long an axis's range is in a 3D plot: its fixed range when the plot set one, otherwise the
/// spread of the data. `None` when there's no spread to measure.
fn scene_axis_length(figure: &PlotFigure, key: &str, log: bool) -> Option<f64> {
    let fixed = figure.layout
                      .pointer(&format!("/scene/{}axis/range", key))
                      .and_then(|r| r.as_array())
                      .and_then(|r| Some((r.first()?.as_f64()?, r.get(1)?.as_f64()?)));
    // Plotly gives a log axis's range in powers of ten already.
    let (min, max) = match fixed {
        Some(range) => range,
        None => {
            let values = trace_values(&figure.traces, key, log);
            let min = values.iter().copied().fold(f64::INFINITY, f64::min);
            let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            (min, max)
        }
    };
    let length = (max - min).abs();
    (length.is_finite() && length > 0.0).then_some(length)
}

/// The layout settings for `equalAxes`, `yScale`, `zScale` and `cube`.
///
/// In 2D Plotly ties the y axis to the x axis (`scaleanchor`). In 3D, equal units are Plotly's
/// `aspectmode: "data"`; other ratios set the box's proportions from the length of each axis's
/// range, so they follow the data like `"data"` does.
fn axis_scale_layout(scale: &PlotAxisScale, figure: &PlotFigure, is_3d: bool, log_x: bool, log_y: bool) -> Value {
    match (scale.mode, is_3d) {
        (PlotAxisMode::Auto, _) | (PlotAxisMode::Cube, false) => json!({}),
        (PlotAxisMode::Cube, true) => json!({ "scene": { "aspectmode": "cube" } }),
        (PlotAxisMode::Ratio, false) => json!({ "yaxis": { "scaleanchor": "x", "scaleratio": scale.y } }),
        (PlotAxisMode::Ratio, true) => {
            if scale.y == 1.0 && scale.z == 1.0 {
                return json!({ "scene": { "aspectmode": "data" } });
            }
            let lengths = (scene_axis_length(figure, "x", log_x),
                           scene_axis_length(figure, "y", log_y),
                           scene_axis_length(figure, "z", false));
            match lengths {
                (Some(x), Some(y), Some(z)) => {
                    let (y, z) = (y * scale.y, z * scale.z);
                    let longest = x.max(y).max(z);
                    json!({ "scene": {
                        "aspectmode": "manual",
                        "aspectratio": { "x": x / longest, "y": y / longest, "z": z / longest },
                    } })
                }
                // A flat axis has no length to scale.
                _ => json!({ "scene": { "aspectmode": "data" } }),
            }
        }
    }
}

/// The Plotly layout: plain by default, with only what the user asked for. Colors are set by the
/// glue script from the page's theme.
pub fn plot_layout<P: PlotlyPlot>(plot: &P, figure: &PlotFigure) -> Value {
    let c = plot.common();
    let mut layout = json!({
        "height": c.height,
        "autosize": true,
        "showlegend": c.legend.unwrap_or(figure.traces.len() > 1),
        "legend": { "orientation": "h", "y": -0.15 },
        "margin": { "l": 48, "r": 16, "t": 16, "b": 40 },
        "hovermode": "closest",
        // Redrawing in another theme keeps the reader's own zoom and rotation.
        "uirevision": "cdrm",
    });
    if plot.is_3d() {
        layout["margin"] = json!({ "l": 0, "r": 0, "t": 0, "b": 0 });
        layout["scene"] = json!({
            "xaxis": axis(&c.x_label, c.grid, c.log_x),
            "yaxis": axis(&c.y_label, c.grid, c.log_y),
            "zaxis": axis(&c.z_label, c.grid, false),
        });
        if let Some(camera) = &c.camera {
            layout["scene"]["camera"] = camera.to_layout();
        }
    } else if plot.is_polar() {
        layout["margin"] = json!({ "l": 48, "r": 48, "t": 32, "b": 32 });
        layout["polar"] = json!({
            "radialaxis": { "showgrid": c.grid, "type": if c.log_x || c.log_y { "log" } else { "-" } },
            "angularaxis": { "showgrid": c.grid },
        });
        // An axis scale compares x with y, and there's neither here.
        merge_json(&mut layout, &figure.layout);
        return layout;
    } else {
        layout["xaxis"] = axis(&c.x_label, c.grid, c.log_x);
        layout["yaxis"] = axis(&c.y_label, c.grid, c.log_y);
    }
    merge_json(&mut layout, &figure.layout);
    merge_json(&mut layout, &axis_scale_layout(&c.axis_scale, figure, plot.is_3d(), c.log_x, c.log_y));
    layout
}

pub fn plot_error_html(name: &str, message: &str) -> String {
    format!(
        r#"<div class="cdrm-plot-error not-prose font-mono text-sm rounded-md border border-destructive text-destructive px-4 py-3 my-4 whitespace-pre-wrap">{}: {}</div>"#,
        name,
        escape_html(message)
    )
}

fn rendered_caption<P: PlotlyPlot>(plot: &P, res: &ArcState) -> ConundrumModalResult<Option<String>> {
    match &plot.common().caption {
        Some(c) => Ok(Some(c.render(Arc::clone(res))?)),
        None => Ok(None),
    }
}

/// The title, compiled as Conundrum for the output being rendered. `None` when it's empty.
fn rendered_title<P: PlotlyPlot>(plot: &P, res: &ArcState) -> ConundrumModalResult<Option<String>> {
    match &plot.common().title {
        Some(t) => Ok(Some(t.render(Arc::clone(res))?.trim().to_string()).filter(|t| !t.is_empty())),
        None => Ok(None),
    }
}

/// The plot for the web: a plain `<figure>` holding the Plotly spec, which the `plot` glue
/// script draws. The title above it and the caption (with `Figure n` for numbered figures) below
/// are compiled Conundrum, not Plotly text, so math and emphasis work in both.
pub fn render_plot_html<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    if let Some(problem) = reported_prop_error(plot, &res) {
        return Ok(plot_error_html(plot.plot_name(), problem));
    }
    let figure = match plot_figure(plot, &res) {
        Ok(f) => f,
        Err(e) => return Ok(plot_error_html(plot.plot_name(), &e)),
    };
    let c = plot.common();
    let spec = json!({
        "data": figure.traces,
        "layout": plot_layout(plot, &figure),
        "themes": { "light": c.theme.light, "dark": c.theme.dark },
        "is3d": plot.is_3d(),
        "hideButtons": c.hide_buttons,
    });
    let caption = figure_caption_html(c.figure_index, rendered_caption(plot, &res)?.as_deref());
    let mut html = format!(r#"<figure id="{}" class="cdrm-plot not-prose w-full my-4">"#, escape_html(&c.dom_id));
    if let Some(title) = rendered_title(plot, &res)? {
        html += &format!(r#"<div class="cdrm-plot-title mb-1 text-center font-semibold">{}</div>"#, title);
    }
    html += &format!(r#"<div class="cdrm-plot-canvas w-full" style="height: {}px" data-cdrm-plot="{}"></div>"#,
                     format_float(c.height),
                     escape_html(&spec.to_string()));
    if let Some(caption) = caption {
        html += &format!(r#"<figcaption class="mt-2 text-sm text-center">{}</figcaption>"#, caption);
    }
    if let Some(error) = &c.theme.error {
        html += &format!(r#"<p class="text-xs text-destructive">{}</p>"#, escape_html(error));
    }
    html += "</figure>";
    Ok(html)
}

fn caption_text<P: PlotlyPlot>(plot: &P, res: &ArcState, bold_label: bool) -> ConundrumModalResult<Option<String>> {
    Ok(figure_caption_text(plot.common().figure_index, rendered_caption(plot, res)?.as_deref(), bold_label))
}

/// A few rows of every trace's values, so AI input can reason about the data.
fn ai_tables(figure: &PlotFigure) -> String {
    let column = |trace: &Value, key: &str| trace.get(key).and_then(|v| v.as_array()).cloned();
    let cell = |v: &Value| match v {
        Value::Number(n) => n.as_f64().map(format_float).unwrap_or_default(),
        Value::String(s) => s.clone(),
        Value::Null => "—".to_string(),
        other => other.to_string(),
    };
    let mut out = String::new();
    // Arrows are split into bands of color, so what hovering says about each is clearer.
    let arrows: Vec<&str> = figure.traces
                                  .iter()
                                  .filter(|trace| trace.get("cdrmColor").is_some())
                                  .filter_map(|trace| trace.get("text")?.as_array())
                                  .flatten()
                                  .filter_map(Value::as_str)
                                  .collect();
    let mut last = "";
    for arrow in arrows.iter().step_by(arrows.len().div_ceil(9).max(1)) {
        if *arrow != last {
            out += &format!("\n{} {}", if out.is_empty() { "\n-" } else { "-" }, arrow.replace("<br>", ", "));
        }
        last = *arrow;
    }
    for trace in &figure.traces {
        // The arrows are above, and the small plot over a histogram repeats its values.
        if !arrows.is_empty() || trace.get("yaxis").and_then(Value::as_str) == Some("y2") {
            continue;
        }
        let name = trace.get("name").and_then(|n| n.as_str()).unwrap_or("values");
        let keys: Vec<&str> = ["labels", "values", "theta", "r", "a", "b", "x", "y", "z", "value"].into_iter()
                                                                 .filter(|k| column(trace, k).is_some_and(|c| c.iter().all(|v| !v.is_array())))
                                                                 .collect();
        if keys.is_empty() {
            continue;
        }
        let columns: Vec<Vec<Value>> = keys.iter().filter_map(|k| column(trace, k)).collect();
        let n = columns.iter().map(|c| c.len()).min().unwrap_or(0);
        if n == 0 {
            continue;
        }
        out += &format!("\n\n{}:\n\n| {} |\n|{}", name, keys.join(" | "), " --- |".repeat(keys.len()));
        let rows = n.min(9);
        for r in 0..rows {
            let i = if rows < 2 { 0 } else { r * (n - 1) / (rows - 1) };
            out += &format!("\n| {} |", columns.iter().map(|c| cell(&c[i])).collect::<Vec<String>>().join(" | "));
        }
    }
    out
}

/// The plot as markdown: what's plotted, and its caption. AI input also gets a sample of the
/// values.
pub fn render_plot_markdown<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    if let Some(problem) = reported_prop_error(plot, &res) {
        return Ok(format!("\n({} error: {})\n", plot.plot_name(), problem));
    }
    let mut text = plot.describe();
    if res.read_arc().contains_modifier(&ConundrumModifier::ForAIInput) {
        if let Ok(figure) = plot_figure(plot, &res) {
            text += &ai_tables(&figure);
        }
    }
    if let Some(caption) = caption_text(plot, &res, true)? {
        text += &format!("\n\n_{}_", caption);
    }
    Ok(format!("\n{}\n", text))
}

pub fn render_plot_plain_text<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    if let Some(problem) = reported_prop_error(plot, &res) {
        return Ok(format!("\n({} error: {})\n", plot.plot_name(), problem));
    }
    let mut text = plot.describe();
    if let Some(caption) = caption_text(plot, &res, false)? {
        text += &format!("\n{}", caption);
    }
    Ok(format!("\n{}\n", text))
}

/// The plot for the terminal: drawn when the plot kind supports it, otherwise a short
/// placeholder saying what it is and where to see it.
pub fn render_plot_terminal<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    use crate::output::text::ansi;
    let error = |message: &str| Ok(ansi::fg(ansi::AnsiColor::Red, &format!("{} error: {}", plot.plot_name(), message)));
    if let Some(problem) = reported_prop_error(plot, &res) {
        return error(problem);
    }
    let figure = match plot_figure(plot, &res) {
        Ok(f) => f,
        Err(e) => return error(&e),
    };
    let mut out = String::new();
    if let Some(title) = rendered_title(plot, &res)? {
        out += &ansi::bold(&title);
        out += "\n";
    }
    match plot.to_terminal_plot(&res, &figure) {
        Some(drawn) => out += &drawn?,
        None => {
            out += &ansi::left_bar(&format!("{}\n{}",
                                           ansi::bold(&plot.describe()),
                                           ansi::dim("Interactive plot. Open the note in Fluster or export it to HTML to see it.")),
                                   ansi::AnsiColor::Cyan)
        }
    }
    if let Some(caption) = caption_text(plot, &res, false)? {
        out += &format!("\n{}", ansi::dim(&caption));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_layouts_deeply() {
        let mut base = json!({ "xaxis": { "showgrid": true, "title": { "text": "x" } }, "height": 300 });
        merge_json(&mut base, &json!({ "xaxis": { "type": "category" }, "barmode": "stack" }));
        assert_eq!(base, json!({ "xaxis": { "showgrid": true, "title": { "text": "x" }, "type": "category" }, "height": 300, "barmode": "stack" }));
    }

    fn figure_3d(z: Value) -> PlotFigure {
        PlotFigure { traces: vec![json!({ "type": "scatter3d", "x": [0, 10], "y": [0, 2], "z": z })],
                     layout: json!({}) }
    }

    #[test]
    fn axis_scale_is_plain_by_default() {
        let auto = PlotAxisScale { mode: PlotAxisMode::Auto, y: 1.0, z: 1.0 };
        assert_eq!(axis_scale_layout(&auto, &figure_3d(json!([0, 1])), false, false, false), json!({}));
        // `cube` only means something in 3D.
        let cube = PlotAxisScale { mode: PlotAxisMode::Cube, y: 1.0, z: 1.0 };
        assert_eq!(axis_scale_layout(&cube, &figure_3d(json!([0, 1])), false, false, false), json!({}));
        assert_eq!(axis_scale_layout(&cube, &figure_3d(json!([0, 1])), true, false, false),
                   json!({ "scene": { "aspectmode": "cube" } }));
    }

    #[test]
    fn equal_axes_tie_y_to_x() {
        let equal = PlotAxisScale { mode: PlotAxisMode::Ratio, y: 1.0, z: 1.0 };
        let figure = figure_3d(json!([0, 1]));
        assert_eq!(axis_scale_layout(&equal, &figure, false, false, false),
                   json!({ "yaxis": { "scaleanchor": "x", "scaleratio": 1.0 } }));
        assert_eq!(axis_scale_layout(&equal, &figure, true, false, false),
                   json!({ "scene": { "aspectmode": "data" } }));
    }

    #[test]
    fn scales_3d_units_from_the_data() {
        // x spans 10, y spans 2 (drawn 2.5x: 5), z spans 4 (rows of heights count).
        let scaled = PlotAxisScale { mode: PlotAxisMode::Ratio, y: 2.5, z: 1.0 };
        let layout = axis_scale_layout(&scaled, &figure_3d(json!([[0, 1], [4, 2]])), true, false, false);
        assert_eq!(layout,
                   json!({ "scene": { "aspectmode": "manual", "aspectratio": { "x": 1.0, "y": 0.5, "z": 0.4 } } }));
        // A flat axis can't be scaled.
        let flat = axis_scale_layout(&scaled, &figure_3d(json!([3, 3])), true, false, false);
        assert_eq!(flat, json!({ "scene": { "aspectmode": "data" } }));
    }

    #[test]
    fn samples_trace_values_for_ai() {
        let figure = PlotFigure { traces: vec![json!({ "name": "squares", "x": [0, 1, 2], "y": [0, 1, 4] })],
                                  layout: json!({}) };
        let tables = ai_tables(&figure);
        assert!(tables.contains("| x | y |") && tables.contains("| 2 | 4 |"), "{}", tables);
    }
}
