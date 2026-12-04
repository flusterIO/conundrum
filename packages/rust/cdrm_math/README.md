# cdrm_math

Symbolic math for [Rhai](https://rhai.rs) scripts, built on [symplex](https://crates.io/crates/symplex). It powers the `<Logic>` blocks in [Conundrum](https://flusterapp.com), and works in any Rhai engine.

- Parse expressions (`expr("x^2 sin(x)")`) or build them with operators (`sym("x") ** 2 + 1`).
- Calculus: derivatives, indefinite and definite integrals, limits, and Taylor (series) expansions.
- Algebra: solve, simplify, expand, factor, collect, cancel and substitute.
- LaTeX output, tested against a real LaTeX parser.
- Compile results into fast numeric functions that evaluate at single points or over arrays.
- Errors that say what was being done, what went wrong and, for common mistakes, how to fix it.

## Use

```rust
let mut engine = rhai::Engine::new();
cdrm_math::register(&mut engine);
let latex: String = engine.eval(r#"expr("x^3").diff("x").latex()"#)?;
```

## The Rhai API

| | |
|---|---|
| `expr("x^2 + 1")`, `expr(3)` | An expression from text or a number. Implicit multiplication (`2x`) is accepted. |
| `sym("x")`, `syms("x y z")` | A symbol, or an array of them. |
| `+ - * / **`, `pow(a, b)`, unary `-` | Between expressions, and with numbers on either side. |
| `sin(e)`, `cos`, `tan`, `asin`, …, `exp`, `ln`, `sqrt`, `abs`, `gamma`, `erf`, … | Functions of an expression. `e.apply("name")` for any other function symplex knows. |
| `e.diff("x")`, `e.diff("x", n)` | The first or `n`th derivative. |
| `e.integrate("x")`, `e.integrate("x", a, b)` | The indefinite or definite integral. |
| `e.limit("x", point)` | The limit. |
| `e.taylor("x", point, order)`, `e.series(…)` | The expansion about `point`, keeping terms below `order`. |
| `e.solve("x")` | An array of the values of `x` that make `e` zero. |
| `e.simplify()`, `e.expand()`, `e.factor()`, `e.factor("x")`, `e.collect("x")`, `e.cancel("x")`, `e.together()` | Rewriting. |
| `e.subs("x", value)`, `e.subs(#{ x: 2, y: "t^2" })` | Substitution. |
| `e.free_symbols()` | The symbols in `e`, by name. |
| `e.value()`, `e.value(#{ x: 2.0 })` | The value as a float. |
| `e.lambdify()`, `e.lambdify("x")`, `e.lambdify(["x", "y"])` | A numeric function (`NumericFn`) of the symbols, in name order unless given. |
| `f.at(x)`, `f.at(x, y)`, `f.at(x, y, z)` | A numeric function at a point; pass arrays to evaluate many points at once. |
| `e.latex()`, `e.to_string()` | LaTeX (without `$`), or plain text. |

Variables can be passed as names (`"x"`) or symbols (`sym("x")`); points, limits and values as expressions, numbers or text.

## Errors

Failures are Rhai runtime errors with a message like:

```text
Couldn't parse `x^2 = 4`: …
Hint: an expression can't contain `=`; to solve `a = b`, use `expr("a - b").solve("x")`
```

From Rust, `cdrm_math::Expr` methods return `Result<_, MathError>` with `operation`, `message` and `hint` fields.

## License

MIT or Apache-2.0, at your option.
