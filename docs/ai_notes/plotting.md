# Plotting (design, 2026-12-04)

Interactive plots for students and academics: data from functions (run in the note's Rhai
runtime), inline arrays or datasets; drawn by plotly.js; themed to match the app.

## Components

All in `packages/rust/conundrum/src/lang/lib/ui/components/academic/plotting/`, one struct and one
config per component, registered like every other component:

| Component | Path | Data |
| --- | --- | --- |
| `LinePlot` (and `Plot`, its old name) | `2d/line_plot` | `y`/`fn` … `y9`, `x`, `xt`/`yt` |
| `ScatterPlot` | `2d/scatter_plot` | same, plus `colorBy`, `size` |
| `BarChart` | `2d/bar_chart` | `labels`/`x`, `values`/`y` … `values9` |
| `PieChart` | `2d/pie_chart` | `labels`, `values`, `donut` |
| `LinePlot3D` | `3d/line_plot` | `xt`/`yt`/`zt`, or `x`/`y`/`z` |
| `ScatterPlot3D` | `3d/scatter_plot` | `x`/`y`/`z` (z may be a function of x, y), `colorBy` |
| `SurfacePlot` | `3d/surface_plot` | `z` as a function of (x, y) or rows of heights |
| `VectorFieldPlot` | `3d/vector_field_plot` | `u`/`v`/`w` as functions of (x, y, z) or arrays; `normalize`, `color` |
| `QuiverPlot` | `2d/quiver_plot` | the same with `u`/`v` |
| `VolumePlot` | `3d/volume_plot` | `value` as a function of (x, y, z) or arrays on a grid |
| `DistributionPlot` | `2d/distribution_plot` | `x`, `groupBy`, `marginal` |
| `CarpetContourPlot` | `2d/carpet_contour_plot` | `x`/`y`/`z` as functions of (a, b) or arrays |
| `PolarPlot` | `2d/polar_plot` | `r` … `r9` as functions of theta or arrays |

`FigRef` (`academic/figure_reference`) references numbered figures.

Shared code is in `plotting/plot_core/`:

- `plotly_plot.rs`: the `PlotlyPlot` trait every plot implements (name, common props, data key,
  `build_figure` → `PlotFigure { traces, layout }`, description, optional terminal drawing).
- `plot_render.rs`: HTML (a plain `<figure>` holding the Plotly spec in `data-cdrm-plot`), markdown,
  plain text (a description; AI input also gets sample values) and terminal output.
- `plot_common_props.rs`: `id`, `caption`, `title`, axis labels, `height`, `legend`, `grid`,
  `logX`/`logY`, theme props, `data`.
- `plot_data.rs`: `PlotInput` (function, numbers, text, rows, dataset column) and `PlotContext`,
  which compiles a plot's functions once and resolves inputs.
- `xy_series.rs`, `xyz_points.rs`: the data properties shared by the 2D and 3D plots.
- `prop_reader.rs`: `PropReader`, which reads a new plot's properties and keeps the first problem.
- `vector_field.rs`: normalizing and coloring, shared by the two vector plots. Plotly can't color one
  trace of arrows by our numbers, so arrows are sorted into 24 bands, one trace each.
- `plot_camera.rs`, `error_bars.rs`: `camera`, and `yError` and its relatives.
- `plot_cache.rs`: the data cache. `plot_terminal.rs`: Braille/text/image terminal output.

## Data

- Functions are called **once with whole arrays** (numpy style) through
  `CompiledFunctions::call_vectorized`; `logic_runtime.rs` registers elementwise `+ - * / % **`,
  math functions and helpers (`arange`, `zeros`, `ones`, `min`, `max`, `cumsum`, `std`) on arrays.
  A function that only works on numbers (an `if x > 0`) falls back to one call per point.
- Surfaces sample a grid in one call (x and y flattened, row per y).
- Datasets: `ecosystem/datasets` (`Dataset`, a registry keyed by name, uniffi
  `register_dataset_csv`). `cdrm` registers `.csv`/`.tsv` files next to the note (or in the project).
  **Fluster still needs a Dataset model** (SwiftData) that registers each dataset with
  `registerDatasetCsv` on launch and on import, for both macOS and iPadOS.

## Cache

`plot_cache.rs`: an in-memory map keyed by a hash of the plot kind, its own properties
(serialized; the functions as written), the note's `Logic` blocks (`LogicRuntime::fingerprint`)
and the dataset's contents. Theme, caption, title and labels aren't in the key. Errors aren't
cached. Cleared when it passes 512 entries.

## Themes

`plotting/themeing/`: `PlotTheme` (app themes, editor themes, colorous palettes and color maps,
harmony templates) implements `PlotThemeTrait` (`to_colormap`, `from_color`, `from_colors`) →
`PlotColorMap { colorway, colorscale }`. `plot_theme_props.rs` resolves `theme`, `lightTheme`,
`darkTheme`, `color`, `colors` into light and dark maps. The default uses `var(--chart-1…12)`, so it
follows the app theme and mode; the glue resolves variables in the page and redraws when the
`dark` class or `data-cdrm-theme` changes.

`plot_theme_choices.rs` exports the themes to hosts: `plot_theme_groups` for a menu, and
`network_theme_json` for the `theme` of a `<cdrm-network>` the host puts on a page of its own. A new
theme has to be put in a group there.

Rust can't know the page's colors, so a trace can carry a note about them that `plot_theme.ts`
(`themeTrace`) replaces: `cdrmColor` (a place on the color scale from 0 to 1) and `cdrmSeries` (which
series' color to share).

No app-wide theme enum was added: plots get the app theme from the CSS variables already.

## Web glue

`src/output/html/glue/component_glue/plot.ts` (vite entry `PLOT`, `build:plot`), output
`plot.es.js` in `conundrum_web_assets` (a hand-stripped copy is committed so `web_asset_str!`
compiles before the next vite build). Every plot id maps to the same script, which runs once.
plotly.js comes from `window.Plotly`, then `window.cdrmLoadPlotly` (Fluster's `webview_utils`
lazily imports its bundled `plotly.js/dist/plotly.min.js`, so plots work offline in the app), then
the plotly CDN (standalone HTML exports; **not offline yet**).

## Terminal

With `terminal_graphics`: line/scatter plots and pie charts as PNGs (plotters on a tiny-skia
canvas, Fira Code labels, `output/text/terminal_plot_image.rs`). Otherwise line/scatter plots in
Braille, bar and pie charts as text bars. 3D plots show a short description.

## Later

- Density (heatmap/contour) and vector field plots.
- Bundle plotly.js into standalone exports for offline use.
- Fluster: Dataset model + import UI; diff the preview DOM so plots aren't recreated on each
  keystroke (the data is cached, but plotly redraws new elements).
