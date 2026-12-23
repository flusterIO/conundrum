# Symbolic math (`cdrm_math`)

`packages/rust/cdrm_math` is an open-source (MIT OR Apache-2.0) crate that adds symbolic math to
Rhai. It wraps [symplex](https://crates.io/crates/symplex) (pinned `=0.60.1`), and Conundrum
registers it in every `<Logic>` engine (`logic_runtime::build_engine`).

## Layout

- `src/latex/`: prints symplex's serialized `ExprTree` (JSON, `#[serde(tag = "type")]`) as LaTeX.
  Independent of symplex's types, so it's tested without symplex. Conventions: sums ordered by
  degree, rational coefficients as `\frac`, `x^{1/2}` as `\sqrt`, `\sin^{2}\left(x\right)`,
  `\mathrm{d}` for differentials, `\operatorname{}` for unknown functions and nodes.
- `src/expr.rs`: `Expr(Ex)` and `NumericFn` (a compiled `CompiledFn` plus its variable names).
  Every fallible method returns `MathResult<T>`.
- `src/error.rs`: `MathError { operation, message, hint }`. `Display` is
  `Couldn't {operation}: {message}` plus a `Hint:` line. Parse errors get hints for unbalanced
  parentheses, `**`, `=` and LaTeX input; symplex errors get hints by variant.
- `src/rhai_api.rs`: `register(&mut Engine)`. One symplex `Context` per engine, captured by the
  constructors (`expr`, `sym`, `syms`); everything else takes the context from its operands.
  Errors become `EvalAltResult::ErrorRuntime(message)`.

## Rhai surface

`expr`, `sym`, `syms`; `+ - * / **` and `pow` with Expr/INT/FLOAT on either side; `sin`, … (list in
`expr::FUNCTIONS`) and `apply(name)`; `diff`, `integrate`, `limit`, `series`/`taylor`, `solve`,
`simplify`, `expand`, `factor`, `collect`, `cancel`, `together`, `subs`, `free_symbols`, `value`,
`lambdify`, `latex`. Variables are names or symbols; points are Expr, numbers or text.

`NumericFn` is evaluated with `at(…)`, never `call`: Rhai special-cases `call` for function
pointers (`KEYWORD_FN_PTR_CALL`).

## In Conundrum

- `LogicOutcome::value_latex` is set when a block's value is an `Expr`. `LogicComponent` renders it
  with KaTeX (`ConundrumString::to_math`): display math under the block, inline math for
  `<Logic inline>`; it falls back to the text form if KaTeX rejects the LaTeX. Markdown gets
  `$…$`/`$$…$$`; AI input and plain text get the text form.
- `latex()` works on every mathematical value, for `cdrm(...)`: `rhai_latex.rs` registers numbers,
  lists and complex numbers; `Matrix`, `Regression` and `Distribution` register theirs in their
  modules. Each gives only the value, without `$` or a left-hand side. A new mathematical type needs
  a `latex` method, a line in `builtin::latex` (so lists of it work) and one in `reference.rs`.
- `rhai_value_format::format_value` shows `Expr` and `NumericFn` by value inside arrays and maps.

## Tests

- `tests/latex.rs`: exact strings for every node type, physics examples, and 5,000 random trees
  that must parse with RaTeX. Conundrum renders with katex-rs, so a KaTeX-only gap would show up
  as the text fallback.
- `tests/rhai.rs`: the Rhai API end to end, checked numerically where symplex's exact form could
  change, plus the error messages.
- `logic_component.rs`: symbolic results render as math; errors are descriptive.

## Not yet

- Error output panel: errors are only shown in place of a block's result.
- Importing Rhai code across notes.
- Matrices, ODEs (`DSolve` prints, but isn't exposed), assumptions on symbols.
