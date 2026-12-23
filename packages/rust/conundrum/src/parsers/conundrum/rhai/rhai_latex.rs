//! `latex()` on the values scripts work with, for writing them into an equation:
//! cdrm(`$$ \mathbf{A} = ${m.latex()} $$`).
//!
//! Each gives only the value, without `$` or a name, so a note can call it what it likes. `Expr`,
//! `NumericFn` and the built-in modules' types register their own; numbers, lists and complex
//! numbers are registered here.

use rhai::{Array, Dynamic, Engine, EvalAltResult, FLOAT, INT, Map, Position};

use super::rhai_value_format::format_float;

/// The most items of a list shown before eliding the middle, as in a matrix.
const MAX_ITEMS: usize = 10;

type LatexResult = Result<String, Box<EvalAltResult>>;

pub(super) fn register(engine: &mut Engine) {
    engine.register_fn("latex", |value: INT| value.to_string());
    engine.register_fn("latex", |value: FLOAT| number_latex(value));
    engine.register_fn("latex", |values: &mut Array| list_latex(values));
    engine.register_fn("latex", |map: &mut Map| -> LatexResult {
              complex_latex(map).map_or_else(|| fail("a map"), Ok)
          });
}

/// A number with the digits notes show it with, and powers of ten written as math.
pub(crate) fn number_latex(value: f64) -> String {
    if value.is_nan() {
        return "\\text{?}".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "\\infty" } else { "-\\infty" }.to_string();
    }
    let text = format_float(value);
    match text.split_once("×10^") {
        Some((digits, exponent)) => format!("{} \\times 10^{{{}}}", digits.trim_end_matches('0').trim_end_matches('.'), exponent),
        None => text,
    }
}

fn value_latex(value: &Dynamic) -> LatexResult {
    if let Ok(i) = value.as_int() {
        return Ok(i.to_string());
    }
    if let Ok(f) = value.as_float() {
        return Ok(number_latex(f));
    }
    if let Some(expression) = value.read_lock::<cdrm_math::Expr>() {
        return Ok(expression.latex());
    }
    if let Some(function) = value.read_lock::<cdrm_math::NumericFn>() {
        return Ok(function.latex());
    }
    if let Some(latex) = crate::ecosystem::modules::builtin::latex(value) {
        return Ok(latex);
    }
    if let Some(values) = value.read_lock::<Array>() {
        return list_latex(&values);
    }
    if let Some(latex) = value.read_lock::<Map>().and_then(|map| complex_latex(&map)) {
        return Ok(latex);
    }
    fail(value.type_name())
}

fn list_latex(values: &[Dynamic]) -> LatexResult {
    let items = if values.len() <= MAX_ITEMS {
        values.iter().map(value_latex).collect::<Result<Vec<_>, _>>()?
    } else {
        let mut items = values[..MAX_ITEMS - 2].iter().map(value_latex).collect::<Result<Vec<_>, _>>()?;
        items.push("\\ldots".to_string());
        items.push(value_latex(&values[values.len() - 1])?);
        items
    };
    Ok(format!("\\left[{}\\right]", items.join(", ")))
}

/// A complex number, which `eigen` gives as `#{ re: 1.0, im: 2.0 }`. `None` for any other map.
fn complex_latex(map: &Map) -> Option<String> {
    let part = |name: &str| map.get(name).and_then(|v| v.as_float().ok().or_else(|| v.as_int().ok().map(|i| i as f64)));
    let (re, im) = (part("re")?, part("im")?);
    if map.len() != 2 {
        return None;
    }
    if im == 0.0 {
        return Some(number_latex(re));
    }
    let size = if im.abs() == 1.0 { String::new() } else { number_latex(im.abs()) };
    let sign = if im < 0.0 { "-" } else { "+" };
    Some(if re != 0.0 {
             format!("{} {} {}i", number_latex(re), sign, size)
         } else if im < 0.0 {
             format!("-{}i", size)
         } else {
             format!("{}i", size)
         })
}

fn fail(what: &str) -> LatexResult {
    let message = format!("`latex` works on numbers, expressions, matrices and other math, and lists of them, not {}.", what);
    Err(Box::new(EvalAltResult::ErrorRuntime(message.into(), Position::NONE)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecosystem::modules::builtin::builtin;

    fn run(code: &str) -> LatexResult {
        let mut engine = Engine::new();
        cdrm_math::register(&mut engine);
        register(&mut engine);
        engine.register_static_module("la", builtin("linear_algebra").unwrap());
        engine.register_static_module("stats", builtin("stats").unwrap());
        engine.eval::<String>(code)
    }

    #[test]
    fn writes_values_as_latex() {
        for (code, expected) in [("42.latex()", "42"),
                                 ("0.5.latex()", "0.5"),
                                 ("(-1.5e20).latex()", "-1.5 \\times 10^{20}"),
                                 ("[1, 2.5].latex()", "\\left[1, 2.5\\right]"),
                                 ("[[1, 2], [3]].latex()", "\\left[\\left[1, 2\\right], \\left[3\\right]\\right]"),
                                 ("[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].latex()", "\\left[1, 2, 3, 4, 5, 6, 7, 8, \\ldots, 11\\right]"),
                                 ("#{ re: 1.0, im: -2.0 }.latex()", "1 - 2i"),
                                 ("#{ re: 0.0, im: 1.0 }.latex()", "i"),
                                 ("la::matrix([[1, 2], [3, 4]]).latex()", "\\begin{bmatrix} 1 & 2 \\\\ 3 & 4 \\end{bmatrix}"),
                                 ("la::vector([1, 2]).latex()", "\\begin{bmatrix} 1 \\\\ 2 \\end{bmatrix}"),
                                 ("stats::linear_regression([0, 1, 2], [1, 3, 5]).latex()", "1 + 2x"),
                                 ("stats::linear_regression([0, 1, 2], [1, -1, -3]).latex()", "1 - 2x"),
                                 ("stats::normal(0, 2).latex()", "\\mathcal{N}\\left(0, 2^{2}\\right)"),
                                 ("stats::normal(0, 1).latex()", "\\mathcal{N}\\left(0, 1\\right)"),
                                 ("stats::f(2, 10).latex()", "F_{2, 10}")]
        {
            assert_eq!(run(code).unwrap(), expected, "{code}");
        }
    }

    #[test]
    fn a_numeric_function_and_a_list_of_expressions_match_the_expression() {
        assert_eq!(run("expr(\"x^2\").lambdify().latex()").unwrap(), run("expr(\"x^2\").latex()").unwrap());
        assert_eq!(run("[sym(\"x\"), 1].latex()").unwrap(), "\\left[x, 1\\right]");
    }

    #[test]
    fn complex_eigenvalues_are_written_with_i() {
        let latex = run("la::matrix([[1, -2], [2, 1]]).eigen().values.latex()").unwrap();
        assert_eq!(latex.matches('i').count() - latex.matches("right").count(), 2, "{latex}");
    }

    #[test]
    fn says_what_has_no_latex() {
        for code in ["[1, \"two\"].latex()", "#{ a: 1 }.latex()"] {
            assert!(run(code).unwrap_err().to_string().contains("`latex` works on numbers"), "{code}");
        }
    }
}
