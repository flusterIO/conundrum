# Rhai logic blocks and plots (design, 2026-12-03)

> The `Plot` component described here was replaced by the plotting components on 2026-12-04
> (`LinePlot`, with `Plot` as an alias). See `plotting.md`.

Goal: Jupyter-like computation inside notes, with no server: `<Logic>` cells run Rhai, and plot
components take arrow functions that run on the same Rhai runtime. First pass; written without a
compiler, so expect fixes on the first `cargo test`.

## Syntax

```conundrum
<Logic>
fn damped(x, k) { exp(-k * x) * cos(x) }
damped(1.0, 0.3)
</Logic>

<Logic render="all">
print("first");
print(damped(2.0, 0.3));
42
</Logic>

The answer is <Logic inline>6 * 7</Logic>.

<Plot fn={(x) => damped(x, 0.3)} fn2={(x) => exp(-0.3 * x)} label="damped" label2="envelope"
      xMin={0} xMax={20} title="Damped oscillation" xLabel="t" yLabel="amplitude" />

<Plot xt={(t) => cos(3 * t)} yt={(t) => sin(2 * t)} tMin={0} tMax={6.2832} title="Lissajous" />
```

## Where the code lives

`Logic` and `Plot` are ordinary components, like every other one: `LogicComponent` and
`PlotComponent` in `packages/rust/conundrum/src/lang/lib/ui/components/computation/`, each built
by `from_props`, registered in `COMPONENT_MAP` and a `ConundrumComponentType` variant, with a
`*_config.rs` (docs) and a docgen config. `Logic` is the one component whose children are raw:
`EmbeddableComponentId::takes_raw_children` makes the component parser pass the code as a single
`Text` element instead of parsing it as Conundrum. The shared Rhai runtime, value formatting and
SVG drawing stay in `parsers/conundrum/rhai/`.

## `<Logic>`

- Children are raw Rhai source (not parsed as Markdown), common indentation removed.
- `render`: `"last"` (default, the block's final value), `"all"` (every `print`/`debug` line, then
  the final value), `"code"` (the source as a code block; it runs for its variables unless it's `private`), `"both"` (code, then
  the last value).
- `inline`: renders inline. Only `"last"` and `"code"` are allowed; anything else shows an inline
  error.
- **Functions are shared across the whole note** (hoisted): every `fn` defined in any `<Logic>`
  block is available in every other block and in plot arrow functions, above or below it. This
  satisfies "available to blocks below".
- **Variables are shared in order** (2026-12-22), like notebook cells: each block starts with what
  the blocks above it left. `private` opts a block out, in both directions.
- Errors render in place (parse or runtime, with line/position) and don't break the note.

## Plots: `<Plot />`

- Function plots: `fn`, `fn2` … `fn9` (one-parameter arrow functions), labels `label`, `label2` …
- Parametric: `xt` + `yt` (arrow functions of t), `tMin`/`tMax` (default 0..2π).
- Range: `xMin`/`xMax` (default -10..10), optional `yMin`/`yMax` (auto otherwise), `samples`
  (default 400, max 5000), `title`, `xLabel`, `yLabel`, `height` (px, default 320), `grid`.
- Rendered as an inline SVG on the Rust side (no JS), colored with `var(--chart-N)`.
  Non-finite values and jumps across asymptotes break the line.
- Markdown / plain text / AI input: a text description plus a few sample points.

## Arrow functions

`(a, b) => expr` or `(a, b) => { statements }` inside a `{…}` prop. Parsed into
`ConundrumLogicToken::Lambda(LogicLambda)` and compiled to a Rhai function at render time, merged
with the note's function library. Rhai syntax inside: `x ** 2` for powers (`^` is XOR), `PI()`,
`sin`, `cos`, `exp`, `ln`, `sqrt`, ….

## Runtime

- `ParseState.logic: LogicRuntime` (Arc, shared by nested states). Parsing registers each block as
  a cell and runs the ones a property needs; `seal()` runs the rest at the end of parsing, in order,
  and rendering only reads the results. Results are cached between compiles (`logic_state.rs`): a
  cell's key covers its code, everything above it and the note's functions. Anything a cell can
  read from outside the note must be added to its key.
- Limits: 2M operations, call depth 64, expression depth 64/32, strings 1 MB, arrays 100k,
  maps 10k, `eval` disabled. Rhai has no file or network access:
  `import` is refused (`NoImports`), because Rhai's default engine loads `.rhai` files from disk.
- Helpers registered now: `linspace(a, b, n)`, `sum(array)`, `mean(array)`.

## Later

- numpy-like array API (element-wise ops, `zeros`, `arange`, `map`, stats), probably as a Rhai
  package in its own crate so the CLI/server can reuse it.
- Interactive re-run in the editor.
- Tree-sitter grammar + Helix highlighting for `<Logic>` bodies (inject Rust highlighting).
- Register `Logic`/`Plot` in the component registry (docs, autocomplete) and the in-app docs.
- Run the `.plainText`/`.markdown` compile targets properly (see Fluster buglog: `run_conundrum`
  always compiles to HTML).

## Symbolic math

`<Logic>` engines also register `cdrm_math` (symbolic expressions, calculus, LaTeX, numeric functions). See `symbolic_math.md`.
