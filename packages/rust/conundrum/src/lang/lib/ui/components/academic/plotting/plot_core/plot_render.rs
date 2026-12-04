use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::{
    lang::{
        lib::ui::components::academic::{
            figure_reference::figure_caption::{figure_caption_html, figure_caption_text},
            plotting::plot_core::{
                plot_cache::{cached_plot_data, plot_cache_key},
                plotly_plot::{PlotFigure, PlotlyPlot},
            },
        },
        runtime::{
            state::{conundrum_error_variant::ConundrumModalResult, parse_state::ConundrumModifier},
            traits::conundrum_input::ArcState,
        },
    },
    parsers::conundrum::rhai::rhai_value_format::{escape_html, format_float},
};

/// The plot's figure: from the cache when its data hasn't changed, built otherwise.
pub fn plot_figure<P: PlotlyPlot>(plot: &P, res: &ArcState) -> Result<Arc<PlotFigure>, String> {
    let key = plot_cache_key(res, plot.plot_name(), &plot.data_key(), plot.common().dataset.as_deref());
    cached_plot_data(key, || plot.build_figure(res))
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

/// The Plotly layout: plain by default, with only what the user asked for. Colors are set by the
/// glue script from the page's theme.
pub fn plot_layout<P: PlotlyPlot>(plot: &P, figure: &PlotFigure) -> Value {
    let c = plot.common();
    let mut layout = json!({
        "height": c.height,
        "autosize": true,
        "showlegend": c.legend.unwrap_or(figure.traces.len() > 1),
        "legend": { "orientation": "h", "y": -0.15 },
        "margin": { "l": 48, "r": 16, "t": if c.title.is_some() { 48 } else { 16 }, "b": 40 },
        "hovermode": "closest",
    });
    if let Some(title) = &c.title {
        layout["title"] = json!({ "text": title });
    }
    if plot.is_3d() {
        layout["margin"] = json!({ "l": 0, "r": 0, "t": if c.title.is_some() { 48 } else { 0 }, "b": 0 });
        layout["scene"] = json!({
            "xaxis": axis(&c.x_label, c.grid, c.log_x),
            "yaxis": axis(&c.y_label, c.grid, c.log_y),
            "zaxis": axis(&c.z_label, c.grid, false),
        });
    } else {
        layout["xaxis"] = axis(&c.x_label, c.grid, c.log_x);
        layout["yaxis"] = axis(&c.y_label, c.grid, c.log_y);
    }
    merge_json(&mut layout, &figure.layout);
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

/// The plot for the web: a plain `<figure>` holding the Plotly spec, which the `plot` glue
/// script draws. The caption (with `Figure n` for numbered figures) is the only decoration.
pub fn render_plot_html<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    if let Some(problem) = plot.prop_error() {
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
    });
    let caption = figure_caption_html(c.figure_index, rendered_caption(plot, &res)?.as_deref());
    let mut html = format!(
        r#"<figure id="{}" class="cdrm-plot not-prose w-full my-4"><div class="cdrm-plot-canvas w-full" style="height: {}px" data-cdrm-plot="{}"></div>"#,
        escape_html(&c.dom_id),
        format_float(c.height),
        escape_html(&spec.to_string())
    );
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
    for trace in &figure.traces {
        let name = trace.get("name").and_then(|n| n.as_str()).unwrap_or("values");
        let keys: Vec<&str> = ["labels", "values", "x", "y", "z"].into_iter()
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
    if let Some(problem) = plot.prop_error() {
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
    if let Some(problem) = plot.prop_error() {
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
    if let Some(problem) = plot.prop_error() {
        return error(problem);
    }
    let figure = match plot_figure(plot, &res) {
        Ok(f) => f,
        Err(e) => return error(&e),
    };
    let mut out = String::new();
    if let Some(title) = &plot.common().title {
        out += &ansi::bold(title);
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

    #[test]
    fn samples_trace_values_for_ai() {
        let figure = PlotFigure { traces: vec![json!({ "name": "squares", "x": [0, 1, 2], "y": [0, 1, 4] })],
                                  layout: json!({}) };
        let tables = ai_tables(&figure);
        assert!(tables.contains("| x | y |") && tables.contains("| 2 | 4 |"), "{}", tables);
    }
}
