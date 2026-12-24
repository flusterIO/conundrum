# cdrm_math

Symbolic math for [Rhai](https://rhai.rs) scripts, built on [symplex](https://crates.io/crates/symplex). It powers the `<Logic>` blocks in [Conundrum](https://flusterapp.com), and works in any Rhai engine.

- Work with symbols, like SymPy: `let x = sym("x"); (x ** 2 * sin(x)).diff(x)`. Expressions can also be parsed from text.
- Calculus: derivatives, indefinite and definite integrals, limits, and Taylor (series) expansions.
- Algebra: solve, simplify, expand, factor, collect, cancel and substitute.
- LaTeX output, tested against a real LaTeX parser.
- Compile results into fast numeric functions that evaluate at single points or over arrays.
- Errors that say what was being done, what went wrong and, for common mistakes, how to fix it.

## Use

```rust
let mut engine = rhai::Engine::new();
cdrm_math::register(&mut engine);
let latex: String = engine.eval(r#"let x = sym("x"); (x ** 3).diff(x).latex()"#)?;
```

## The Rhai API

| | |
|---|---|
| `sym("x")`, `syms("x y z")` | A symbol, or an array of them. |
| `expr("x^2 + 1")`, `expr(3)` | An expression from text, or an exact number. Implicit multiplication (`2x`) is accepted. |
| `rational(1, 3)`, `rational("0.1")` | An exact fraction. Decimals are read as they're written, so 0.1 is 1/10. |
| `+ - * / **`, `pow(a, b)`, unary `-` | Between expressions, and with numbers on either side. |
| `sin(e)`, `cos`, `tan`, `asin`, …, `exp`, `ln`, `sqrt`, `abs`, `gamma`, `erf`, … | Functions of an expression. `e.apply("name")` for any other function symplex knows. |
| `e.diff(x)`, `e.diff(x, n)` | The first or `n`th derivative. |
| `e.integrate(x)`, `e.integrate(x, a, b)` | The indefinite or definite integral. |
| `e.limit(x, point)` | The limit. |
| `e.taylor(x, point, order)`, `e.series(…)` | The expansion about `point`, keeping terms below `order`. |
| `e.solve(x)` | An array of the values of `x` that make `e` zero. |
| `e.simplify()`, `e.expand()`, `e.factor()`, `e.factor(x)`, `e.collect(x)`, `e.cancel(x)`, `e.together()` | Rewriting. |
| `e.subs(x, value)`, `e.subs(#{ x: 2, y: t ** 2 })` | Substitution. |
| `e.numerator()`, `e.denominator()` | The top and bottom of `e` as one fraction. |
| `e.free_symbols()` | The symbols in `e`. |
| `e.value()`, `e.value(#{ x: 2.0 })` | The value as a float. |
| `e.lambdify()`, `e.lambdify([x, y])` | A numeric function (`NumericFn`) of the symbols, in name order unless given. |
| `f.latex()` | LaTeX for the expression a numeric function computes. |
| `f.at(x)`, `f.at(x, y)`, `f.at(x, y, z)` | A numeric function at a point; pass arrays to evaluate many points at once. |
| `e.to_python()`, `e.to_numpy()` | A Python expression, with `math` or NumPy. NumPy code falls back to `math` for functions NumPy lacks. |
| `e.to_python_fn("name")`, `e.to_numpy_fn(…)`, `e.to_rust_fn(…)` | A whole function. Pass `[t, x]` after the name to set the order of its arguments. |
| `e.latex()`, `e.to_string()` | LaTeX (without `$`), or plain text. |

Variables are symbols, or their names as a shortcut (`e.diff("x")`). Points, limits and values can be expressions, numbers or text. Rhai functions work on symbols and numbers alike, so `fn f(t) { t ** 2 + 1 }` gives an expression for `f(sym("t"))` and a number for `f(2.0)`.

## Errors

Failures are Rhai runtime errors with a message like:

```text
Couldn't parse `x^2 = 4`: …
Hint: an expression can't contain `=`; to solve `a = b`, solve `a - b`, as in `(a - b).solve(x)`
```

From Rust, `cdrm_math::Expr` methods return `Result<_, MathError>` with `operation`, `message` and `hint` fields.

## License

Licensed under the [Conundrum License](https://flusterapp.com/license). Free for personal use; distribution requires a Distribution License.
