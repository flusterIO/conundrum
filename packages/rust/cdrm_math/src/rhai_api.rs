//! The Rhai API: `expr("x^2")`, `sym("x")`, arithmetic, calculus, algebra, LaTeX and numeric
//! functions. See the crate docs for the full list.
//!
//! Errors are Rhai runtime errors whose message is a [`MathError`]'s `Display`: what was being
//! done, what went wrong and, for the usual mistakes, a hint.

use rhai::{Array, Dynamic, Engine, EvalAltResult, FLOAT, INT, ImmutableString, Map, Position};
use symplex::prelude::Context;

use crate::{
    error::{MathError, MathResult},
    expr::{Expr, FUNCTIONS, NumericFn},
};

type RhaiResult<T> = Result<T, Box<EvalAltResult>>;

/// Registers the `Expr` and `NumericFn` types and every function on `engine`.
///
/// Expressions made in this engine share one symplex [`Context`].
pub fn register(engine: &mut Engine) {
    let ctx = Context::new();

    engine.register_type_with_name::<Expr>("Expr").register_type_with_name::<NumericFn>("NumericFn");

    register_building(engine, &ctx);
    register_arithmetic(engine);
    register_functions(engine);
    register_calculus(engine);
    register_algebra(engine);
    register_numbers(engine);
    register_output(engine);
}

// MARK: Building

fn register_building(engine: &mut Engine, ctx: &Context) {
    let c = ctx.clone();
    engine.register_fn("expr", move |source: &str| rhai_result(Expr::parse(&c, source)));
    // Numbers as exact expressions, so `expr(1) / 3` stays 1/3.
    let c = ctx.clone();
    engine.register_fn("expr", move |n: INT| Expr::int(&c, n));
    let c = ctx.clone();
    engine.register_fn("expr", move |v: FLOAT| rhai_result(Expr::float(&c, v)));
    engine.register_fn("expr", |e: Expr| e);

    let c = ctx.clone();
    engine.register_fn("sym", move |name: &str| rhai_result(Expr::symbol(&c, name)));
    // `syms("x y z")` or `syms("x, y, z")`.
    let c = ctx.clone();
    engine.register_fn("syms", move |names: &str| -> RhaiResult<Array> {
              names.split(|ch: char| ch == ',' || ch.is_whitespace())
                   .filter(|n| !n.is_empty())
                   .map(|n| rhai_result(Expr::symbol(&c, n)).map(Dynamic::from))
                   .collect()
          });
}

// MARK: Arithmetic

/// `+ - * / **` between expressions, and between an expression and a number on either side.
fn register_arithmetic(engine: &mut Engine) {
    macro_rules! binary {
        ($op:literal, $f:expr) => {{
            let f: fn(&Expr, &Expr) -> MathResult<Expr> = $f;
            engine.register_fn($op, move |a: Expr, b: Expr| rhai_result(f(&a, &b)));
            engine.register_fn($op, move |a: Expr, b: INT| {
                      let b = Expr::int(&a.context(), b);
                      rhai_result(f(&a, &b))
                  });
            engine.register_fn($op, move |a: INT, b: Expr| {
                      let a = Expr::int(&b.context(), a);
                      rhai_result(f(&a, &b))
                  });
            engine.register_fn($op, move |a: Expr, b: FLOAT| {
                      let b = rhai_result(Expr::float(&a.context(), b))?;
                      rhai_result(f(&a, &b))
                  });
            engine.register_fn($op, move |a: FLOAT, b: Expr| {
                      let a = rhai_result(Expr::float(&b.context(), a))?;
                      rhai_result(f(&a, &b))
                  });
        }};
    }
    binary!("+", |a, b| Ok(a.add(b)));
    binary!("-", |a, b| Ok(a.sub(b)));
    binary!("*", |a, b| Ok(a.mul(b)));
    binary!("/", |a, b| a.div(b));
    binary!("**", |a, b| Ok(a.pow(b)));
    binary!("pow", |a, b| Ok(a.pow(b)));

    engine.register_fn("-", |a: Expr| a.neg());
    engine.register_fn("+", |a: Expr| a);
    engine.register_fn("==", |a: Expr, b: Expr| a == b);
    engine.register_fn("!=", |a: Expr, b: Expr| a != b);
}

/// `sin(e)`, `exp(e)`, … on expressions, alongside Rhai's versions for numbers.
fn register_functions(engine: &mut Engine) {
    for &name in FUNCTIONS {
        engine.register_fn(name, move |e: Expr| rhai_result(e.apply(name)));
    }
    // A named function that isn't in the list: `e.apply("besselj")`.
    engine.register_fn("apply", |e: &mut Expr, name: &str| rhai_result(e.apply(name)));
}

// MARK: Calculus

fn register_calculus(engine: &mut Engine) {
    engine.register_fn("diff", |e: &mut Expr, var: Dynamic| {
              let var = to_var(e, &var, "differentiate")?;
              rhai_result(e.diff(&var))
          });
    engine.register_fn("diff", |e: &mut Expr, var: Dynamic, n: INT| {
              let var = to_var(e, &var, "differentiate")?;
              let n = to_count(n, "differentiate", "the number of derivatives")?;
              rhai_result(e.diff_n(&var, n))
          });

    engine.register_fn("integrate", |e: &mut Expr, var: Dynamic| {
              let var = to_var(e, &var, "integrate")?;
              rhai_result(e.integrate(&var))
          });
    engine.register_fn("integrate", |e: &mut Expr, var: Dynamic, lower: Dynamic, upper: Dynamic| {
              let var = to_var(e, &var, "integrate")?;
              let lower = to_expr(e, &lower, "the lower limit")?;
              let upper = to_expr(e, &upper, "the upper limit")?;
              rhai_result(e.integrate_definite(&var, &lower, &upper))
          });

    engine.register_fn("limit", |e: &mut Expr, var: Dynamic, point: Dynamic| {
              let var = to_var(e, &var, "take a limit")?;
              let point = to_expr(e, &point, "the limit point")?;
              rhai_result(e.limit(&var, &point))
          });

    // `series` and its alias `taylor`: terms below `order`, about `point`.
    for name in ["series", "taylor"] {
        engine.register_fn(name, |e: &mut Expr, var: Dynamic, point: Dynamic, order: INT| {
                  let var = to_var(e, &var, "expand as a series")?;
                  let point = to_expr(e, &point, "the expansion point")?;
                  let order = to_count(order, "expand as a series", "the order")?;
                  rhai_result(e.series(&var, &point, order as u32))
              });
    }
}

// MARK: Algebra

fn register_algebra(engine: &mut Engine) {
    engine.register_fn("solve", |e: &mut Expr, var: Dynamic| -> RhaiResult<Array> {
              let var = to_var(e, &var, "solve")?;
              Ok(rhai_result(e.solve(&var))?.into_iter().map(Dynamic::from).collect())
          });
    engine.register_fn("simplify", |e: &mut Expr| e.simplify());
    engine.register_fn("expand", |e: &mut Expr| e.expand());
    engine.register_fn("together", |e: &mut Expr| e.together());
    engine.register_fn("factor", |e: &mut Expr| e.factor());
    engine.register_fn("factor", |e: &mut Expr, var: Dynamic| {
              let var = to_var(e, &var, "factor")?;
              rhai_result(e.factor_in(&var))
          });
    engine.register_fn("collect", |e: &mut Expr, var: Dynamic| {
              let var = to_var(e, &var, "collect terms")?;
              rhai_result(e.collect(&var))
          });
    engine.register_fn("cancel", |e: &mut Expr, var: Dynamic| {
              let var = to_var(e, &var, "cancel common factors")?;
              rhai_result(e.cancel(&var))
          });

    engine.register_fn("subs", |e: &mut Expr, var: Dynamic, value: Dynamic| {
              let var = to_var(e, &var, "substitute")?;
              let value = to_expr(e, &value, "the substituted value")?;
              Ok::<Expr, Box<EvalAltResult>>(e.subs(&var, &value))
          });
    // `e.subs(#{ x: 2, y: expr("t^2") })`
    engine.register_fn("subs", |e: &mut Expr, values: Map| -> RhaiResult<Expr> {
              let mut out = e.clone();
              for (name, value) in values {
                  let var = rhai_result(Expr::symbol(&e.context(), &name))?;
                  let value = to_expr(e, &value, &format!("the value of `{}`", name))?;
                  out = out.subs(&var, &value);
              }
              Ok(out)
          });
    engine.register_fn("free_symbols", |e: &mut Expr| -> Array {
              e.free_symbols().into_iter().map(Dynamic::from).collect()
          });
}

// MARK: Numbers

fn register_numbers(engine: &mut Engine) {
    engine.register_fn("value", |e: &mut Expr| rhai_result(e.value()));
    // `e.value(#{ x: 2.0 })`
    engine.register_fn("value", |e: &mut Expr, values: Map| -> RhaiResult<FLOAT> {
              let mut pairs = Vec::with_capacity(values.len());
              for (name, value) in values {
                  let var = rhai_result(Expr::symbol(&e.context(), &name))?;
                  pairs.push((var, to_float(&value, &format!("the value of `{}`", name))?));
              }
              rhai_result(e.value_with(&pairs))
          });
    engine.register_fn("to_float", |e: &mut Expr| rhai_result(e.value()));

    // `e.lambdify()` takes the symbols in name order; `e.lambdify(["t", "x"])` sets the order.
    engine.register_fn("lambdify", |e: &mut Expr| {
              let vars: Vec<String> = e.free_symbols().iter().map(Expr::to_string).collect();
              rhai_result(e.lambdify(&vars))
          });
    engine.register_fn("lambdify", |e: &mut Expr, var: &str| rhai_result(e.lambdify(&[var.to_string()])));
    engine.register_fn("lambdify", |e: &mut Expr, vars: Array| -> RhaiResult<NumericFn> {
              let vars = vars.iter()
                             .map(|v| {
                                 if let Some(s) = v.clone().try_cast::<ImmutableString>() {
                                     Ok(s.to_string())
                                 } else if let Some(x) = v.clone().try_cast::<Expr>() {
                                     Ok(x.to_string())
                                 } else {
                                     Err(rhai_error(MathError::new("make a numeric function",
                                                                   format!("a variable must be a name or a symbol, not {}",
                                                                           v.type_name()))))
                                 }
                             })
                             .collect::<RhaiResult<Vec<String>>>()?;
              rhai_result(e.lambdify(&vars))
          });

    // `f.at(x)`, `f.at(x, y)`, `f.at(x, y, z)`. Each argument is a number, or an array (all the
    // same length) to evaluate at many points at once. Not `call`, which Rhai keeps for function
    // pointers.
    engine.register_fn("at", |f: &mut NumericFn, a: Dynamic| at(f, &[a]));
    engine.register_fn("at", |f: &mut NumericFn, a: Dynamic, b: Dynamic| at(f, &[a, b]));
    engine.register_fn("at", |f: &mut NumericFn, a: Dynamic, b: Dynamic, c: Dynamic| at(f, &[a, b, c]));
    engine.register_get("vars", |f: &mut NumericFn| -> Array {
              f.vars().iter().map(|v| Dynamic::from(v.clone())).collect()
          });
    engine.register_get("arity", |f: &mut NumericFn| f.arity() as INT);
}

/// A numeric function at a point, or elementwise over arrays.
fn at(f: &NumericFn, args: &[Dynamic]) -> RhaiResult<Dynamic> {
    if args.iter().any(|a| a.is_array()) {
        let columns = args.iter()
                          .enumerate()
                          .map(|(i, a)| match a.clone().try_cast::<Array>() {
                              Some(values) => values.iter()
                                                    .map(|v| to_float(v, &format!("argument {}", i + 1)))
                                                    .collect::<RhaiResult<Vec<f64>>>(),
                              None => Err(rhai_error(MathError::new(
                                  "evaluate a numeric function",
                                  "pass all arrays or all numbers, not a mix",
                              ))),
                          })
                          .collect::<RhaiResult<Vec<Vec<f64>>>>()?;
        let values = rhai_result(f.call_many(&columns))?;
        return Ok(Dynamic::from_array(values.into_iter().map(Dynamic::from_float).collect()));
    }
    let values = args.iter()
                     .enumerate()
                     .map(|(i, a)| to_float(a, &format!("argument {}", i + 1)))
                     .collect::<RhaiResult<Vec<f64>>>()?;
    rhai_result(f.call(&values)).map(Dynamic::from_float)
}

// MARK: Output

fn register_output(engine: &mut Engine) {
    engine.register_fn("latex", |e: &mut Expr| e.latex());
    engine.register_fn("latex", |f: &mut NumericFn| f.latex());
    engine.register_fn("to_string", |e: &mut Expr| e.to_string());
    engine.register_fn("to_debug", |e: &mut Expr| format!("{:?}", e));
    engine.register_fn("to_string", |f: &mut NumericFn| format!("{:?}", f));
    engine.register_fn("to_debug", |f: &mut NumericFn| format!("{:?}", f));
    // String interpolation and `+` with strings.
    engine.register_fn("+", |s: ImmutableString, e: Expr| format!("{}{}", s, e));
    engine.register_fn("+", |e: Expr, s: ImmutableString| format!("{}{}", e, s));
}

// MARK: Conversions

fn rhai_error(e: MathError) -> Box<EvalAltResult> {
    Box::new(EvalAltResult::ErrorRuntime(e.to_string().into(), Position::NONE))
}

fn rhai_result<T>(r: MathResult<T>) -> RhaiResult<T> {
    r.map_err(rhai_error)
}

/// A Rhai value as an expression: an `Expr`, a number, or a string to parse.
fn to_expr(like: &Expr, value: &Dynamic, what: &str) -> RhaiResult<Expr> {
    let ctx = like.context();
    if let Some(e) = value.clone().try_cast::<Expr>() {
        Ok(e)
    } else if let Ok(n) = value.as_int() {
        Ok(Expr::int(&ctx, n))
    } else if let Ok(v) = value.as_float() {
        rhai_result(Expr::float(&ctx, v))
    } else if let Some(s) = value.clone().try_cast::<ImmutableString>() {
        rhai_result(Expr::parse(&ctx, &s))
    } else {
        Err(rhai_error(MathError::new(format!("use {}", what),
                                      format!("expected an expression, number or string, but got {}",
                                              value.type_name()))))
    }
}

/// A variable: a symbol `Expr` or its name.
fn to_var(like: &Expr, value: &Dynamic, operation: &str) -> RhaiResult<Expr> {
    if let Some(s) = value.clone().try_cast::<ImmutableString>() {
        return rhai_result(Expr::symbol(&like.context(), &s));
    }
    if let Some(e) = value.clone().try_cast::<Expr>() {
        return Ok(e);
    }
    Err(rhai_error(MathError::new(format!("{} {}", operation, like),
                                  format!("the variable must be a symbol or its name, but got {}",
                                          value.type_name()))
                   .with_hint("pass a name like \"x\", or a symbol from `sym(\"x\")`")))
}

fn to_float(value: &Dynamic, what: &str) -> RhaiResult<f64> {
    if let Ok(v) = value.as_float() {
        Ok(v)
    } else if let Ok(n) = value.as_int() {
        Ok(n as f64)
    } else if let Some(e) = value.clone().try_cast::<Expr>() {
        rhai_result(e.value())
    } else {
        Err(rhai_error(MathError::new(format!("use {}", what), format!("expected a number, but got {}", value.type_name()))))
    }
}

fn to_count(n: INT, operation: &str, what: &str) -> RhaiResult<usize> {
    if (0..=1000).contains(&n) {
        Ok(n as usize)
    } else {
        Err(rhai_error(MathError::new(operation, format!("{} must be between 0 and 1000, but got {}", what, n))))
    }
}
