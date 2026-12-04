//! The printer: symplex's expression tree (as JSON, see [`super`]) to LaTeX.
//!
//! Output follows KaTeX's (and RaTeX's) supported syntax, so it renders the same in the web
//! views, the standalone HTML export and the terminal. Conventions:
//!
//! - sums are ordered by degree, highest first, with `-` folded into subtraction;
//! - products put the numeric coefficient first, and negative powers and rational coefficients
//!   become one `\frac`;
//! - `x^{1/2}` is `\sqrt{x}`, `x^{1/n}` is `\sqrt[n]{x}`;
//! - functions use `\left( … \right)`, and integer powers of trig functions are written
//!   `\sin^{2}\left(x\right)`;
//! - derivatives and integrals use an upright d: `\frac{\mathrm{d}}{\mathrm{d}x}`, `\mathrm{d}x`.

use serde_json::{Map, Value};

use super::symbols::{function_name_latex, symbol_latex};

/// Binding strength, from loosest to tightest. A child is wrapped in parentheses when it binds
/// more loosely than its position needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Prec {
    Relation,
    Sum,
    Product,
    /// A leading minus sign: tighter than a sum, but still needs parentheses as a power's base.
    Unary,
    Power,
    Atom,
}

struct Printed {
    latex: String,
    prec: Prec,
}

impl Printed {
    fn new(latex: impl Into<String>, prec: Prec) -> Self {
        Printed { latex: latex.into(),
                  prec }
    }

    fn atom(latex: impl Into<String>) -> Self {
        Printed::new(latex, Prec::Atom)
    }

    /// The LaTeX, in parentheses if it binds more loosely than `needed`.
    fn at(&self, needed: Prec) -> String {
        if self.prec < needed {
            paren(&self.latex)
        } else {
            self.latex.clone()
        }
    }
}

fn paren(inner: &str) -> String {
    format!("\\left({}\\right)", inner)
}

fn kind(node: &Value) -> &str {
    match node {
        Value::Object(map) => map.get("type").and_then(Value::as_str).unwrap_or(""),
        Value::String(s) => s.as_str(),
        _ => "",
    }
}

fn field<'a>(node: &'a Value, name: &str) -> Option<&'a Value> {
    node.as_object().and_then(|m| m.get(name))
}

fn list<'a>(node: &'a Value, name: &str) -> &'a [Value] {
    field(node, name).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn text<'a>(node: &'a Value, name: &str) -> &'a str {
    field(node, name).and_then(Value::as_str).unwrap_or("")
}

/// A numeric field that may be serialized as a number or a string.
fn int_field(node: &Value, name: &str) -> Option<i64> {
    match field(node, name)? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

/// An exact rational literal as (numerator, denominator) strings, denominator positive.
fn rational(node: &Value) -> Option<(String, String)> {
    if kind(node) != "Num" {
        return None;
    }
    let read = |name: &str| match field(node, name)? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let numer = read("numer")?;
    let denom = read("denom").unwrap_or_else(|| String::from("1"));
    Some((numer, denom))
}

fn is_negative_number(node: &Value) -> bool {
    rational(node).is_some_and(|(n, _)| n.starts_with('-'))
}

fn is_one(node: &Value) -> bool {
    rational(node).is_some_and(|(n, d)| n == "1" && d == "1")
}

fn is_minus_one(node: &Value) -> bool {
    rational(node).is_some_and(|(n, d)| n == "-1" && d == "1")
}

fn num_value(n: &str) -> Value {
    serde_json::json!({ "type": "Num", "numer": n, "denom": "1" })
}

/// The number with its sign flipped.
fn negate_number(node: &Value) -> Value {
    let (n, d) = rational(node).unwrap_or_default();
    let flipped = match n.strip_prefix('-') {
        Some(abs) => abs.to_string(),
        None => format!("-{}", n),
    };
    serde_json::json!({ "type": "Num", "numer": flipped, "denom": d })
}

/// Whether a term prints with a leading minus, and the term without it. Used to write sums as
/// `a - b` rather than `a + -b`.
fn split_sign(term: &Value) -> (bool, Value) {
    match kind(term) {
        "Neg" => (true, field(term, "inner").cloned().unwrap_or(Value::Null)),
        "Num" if is_negative_number(term) => (true, negate_number(term)),
        "Mul" => {
            let factors = list(term, "factors");
            match factors.first() {
                Some(first) if is_negative_number(first) => {
                    let mut rest: Vec<Value> = factors[1..].to_vec();
                    if !is_minus_one(first) {
                        rest.insert(0, negate_number(first));
                    }
                    let positive = match rest.len() {
                        0 => num_value("1"),
                        1 => rest.remove(0),
                        _ => serde_json::json!({ "type": "Mul", "factors": rest }),
                    };
                    (true, positive)
                }
                _ => (false, term.clone()),
            }
        }
        _ => (false, term.clone()),
    }
}

/// A term's polynomial degree, for ordering sums: powers of symbols count their exponent,
/// products add up, numbers are 0.
fn degree(node: &Value) -> i64 {
    match kind(node) {
        "Num" => 0,
        "Symbol" => 1,
        "Neg" => field(node, "inner").map(degree).unwrap_or(0),
        "Mul" => list(node, "factors").iter().map(degree).sum(),
        "Pow" => {
            let base = field(node, "base").map(degree).unwrap_or(0);
            let exp = field(node, "exp").and_then(rational).and_then(|(n, d)| {
                                                         if d == "1" { n.parse::<i64>().ok() } else { None }
                                                     });
            match exp {
                Some(e) if base > 0 => base * e,
                _ => base,
            }
        }
        // Constants and functions sort among the low-degree terms.
        _ => 0,
    }
}

/// Function nodes with one argument, by tree type: (LaTeX command, whether integer powers go on
/// the name, like \sin^{2}).
fn unary_function(kind: &str) -> Option<(&'static str, bool)> {
    Some(match kind {
        "Sin" => ("\\sin", true),
        "Cos" => ("\\cos", true),
        "Tan" => ("\\tan", true),
        "Asin" => ("\\arcsin", false),
        "Acos" => ("\\arccos", false),
        "Atan" => ("\\arctan", false),
        "Sinh" => ("\\sinh", true),
        "Cosh" => ("\\cosh", true),
        "Tanh" => ("\\tanh", true),
        "Asinh" => ("\\operatorname{arsinh}", false),
        "Acosh" => ("\\operatorname{arcosh}", false),
        "Atanh" => ("\\operatorname{artanh}", false),
        "Ln" => ("\\ln", true),
        "Sign" => ("\\operatorname{sgn}", false),
        "Heaviside" => ("\\theta", false),
        "DiracDelta" => ("\\delta", false),
        "Gamma" => ("\\Gamma", false),
        "LogGamma" => ("\\log\\Gamma", false),
        "Digamma" => ("\\psi", false),
        "Erf" => ("\\operatorname{erf}", false),
        "Erfc" => ("\\operatorname{erfc}", false),
        "LambertW" => ("W", false),
        "Re" => ("\\operatorname{Re}", false),
        "Im" => ("\\operatorname{Im}", false),
        "Arg" => ("\\arg", false),
        "Si" => ("\\operatorname{Si}", false),
        "Ci" => ("\\operatorname{Ci}", false),
        "Ei" => ("\\operatorname{Ei}", false),
        "Li" => ("\\operatorname{li}", false),
        "Zeta" => ("\\zeta", false),
        _ => return None,
    })
}

fn args_latex(args: &[Value]) -> String {
    args.iter().map(|a| print(a).latex).collect::<Vec<String>>().join(", ")
}

/// A differential: `\mathrm{d}x`, with the variable in parentheses if it isn't an atom.
fn differential(var: &Value) -> String {
    format!("\\mathrm{{d}}{}", print(var).at(Prec::Atom))
}

/// The body of an integral, sum or limit: parenthesized if it's a sum.
fn operand(body: &Value) -> String {
    print(body).at(Prec::Product)
}

fn print_add(terms: &[Value]) -> Printed {
    if terms.is_empty() {
        return Printed::atom("0");
    }
    let mut ordered: Vec<&Value> = terms.iter().collect();
    // Stable, so terms of equal degree keep symplex's canonical order.
    ordered.sort_by_key(|t| std::cmp::Reverse(degree(t)));
    let mut out = String::new();
    for (i, term) in ordered.iter().enumerate() {
        let (negative, positive) = split_sign(term);
        let body = print(&positive).at(Prec::Product);
        match (i, negative) {
            (0, true) => out += &format!("-{}", body),
            (0, false) => out += &body,
            (_, true) => out += &format!(" - {}", body),
            (_, false) => out += &format!(" + {}", body),
        }
    }
    Printed::new(out, Prec::Sum)
}

/// Joins the factors of a product: a `\cdot` between two numbers (or before a factor that starts
/// with a digit), a thin space otherwise.
fn join_factors(parts: &[String]) -> String {
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            let starts_with_digit = part.chars().next().is_some_and(|c| c.is_ascii_digit());
            out += if starts_with_digit { " \\cdot " } else { " " };
        }
        out += part;
    }
    out
}

fn print_mul(factors: &[Value]) -> Printed {
    if factors.is_empty() {
        return Printed::atom("1");
    }
    let mut negative = false;
    let mut numer: Vec<String> = Vec::new();
    let mut denom: Vec<String> = Vec::new();
    for factor in factors {
        if let Some((n, d)) = rational(factor) {
            let (sign, n) = match n.strip_prefix('-') {
                Some(abs) => (true, abs.to_string()),
                None => (false, n),
            };
            negative ^= sign;
            // A coefficient of 1 (from -1) disappears unless it's all there is.
            if n != "1" || (factors.len() == 1 && d == "1") {
                numer.push(n);
            }
            if d != "1" {
                denom.push(d);
            }
            continue;
        }
        // x^{-n} goes under the fraction bar as x^{n}.
        if kind(factor) == "Pow" {
            if let Some(exp) = field(factor, "exp").filter(|e| is_negative_number(e)) {
                let base = field(factor, "base").cloned().unwrap_or(Value::Null);
                let positive_exp = negate_number(exp);
                let flipped = if is_one(&positive_exp) {
                    base
                } else {
                    serde_json::json!({ "type": "Pow", "base": base, "exp": positive_exp })
                };
                denom.push(print(&flipped).at(Prec::Product));
                continue;
            }
        }
        // Sums always need parentheses as a factor; a negation only after the first factor.
        let needed = if numer.is_empty() { Prec::Unary } else { Prec::Power };
        numer.push(print(factor).at(needed));
    }
    let top = if numer.is_empty() { String::from("1") } else { join_factors(&numer) };
    let body = if denom.is_empty() {
        top
    } else {
        format!("\\frac{{{}}}{{{}}}", top, join_factors(&denom))
    };
    if negative {
        Printed::new(format!("-{}", body), Prec::Unary)
    } else {
        Printed::new(body, Prec::Product)
    }
}

fn print_pow(base: &Value, exp: &Value) -> Printed {
    // Roots: x^{1/2} and x^{1/n}.
    if let Some((n, d)) = rational(exp) {
        if n == "1" && d == "2" {
            return Printed::atom(format!("\\sqrt{{{}}}", print(base).latex));
        }
        if n == "1" && d != "1" {
            return Printed::atom(format!("\\sqrt[{}]{{{}}}", d, print(base).latex));
        }
        if n == "-1" && d == "1" {
            return Printed::atom(format!("\\frac{{1}}{{{}}}", print(base).latex));
        }
        if n.starts_with('-') {
            let flipped = serde_json::json!({ "type": "Pow", "base": base, "exp": negate_number(exp) });
            return Printed::atom(format!("\\frac{{1}}{{{}}}", print(&flipped).latex));
        }
        // sin^{2}(x): integer powers of trig and log functions go on the name.
        if d == "1" {
            if let Some((command, power_on_name)) = unary_function(kind(base)) {
                if power_on_name {
                    let arg = field(base, "arg").cloned().unwrap_or(Value::Null);
                    return Printed::atom(format!("{}^{{{}}}{}", command, n, paren(&print(&arg).latex)));
                }
            }
        }
    }
    // e^{x} is written as exp's base.
    let base_latex = if kind(base) == "E" { String::from("e") } else { print(base).at(Prec::Atom) };
    Printed::new(format!("{}^{{{}}}", base_latex, print(exp).latex), Prec::Power)
}

fn print_relation(node: &Value, op: &str) -> Printed {
    let lhs = field(node, "lhs").map(print).map(|p| p.at(Prec::Sum)).unwrap_or_default();
    let rhs = field(node, "rhs").map(print).map(|p| p.at(Prec::Sum)).unwrap_or_default();
    Printed::new(format!("{} {} {}", lhs, op, rhs), Prec::Relation)
}

fn print_bounded(node: &Value, command: &str) -> Printed {
    let var = field(node, "var").map(print).map(|p| p.latex).unwrap_or_default();
    let lower = field(node, "lower").map(print).map(|p| p.latex).unwrap_or_default();
    let upper = field(node, "upper").map(print).map(|p| p.latex).unwrap_or_default();
    let body = field(node, "body").map(operand).unwrap_or_default();
    Printed::new(format!("{}_{{{} = {}}}^{{{}}} {}", command, var, lower, upper, body), Prec::Product)
}

/// The derivative's order and innermost body, for nested derivatives in the same variable.
fn derivative_parts(node: &Value) -> (u32, Value, Value) {
    let var = field(node, "var").cloned().unwrap_or(Value::Null);
    let mut body = field(node, "body").cloned().unwrap_or(Value::Null);
    let mut order = 1;
    while kind(&body) == "Derivative" && field(&body, "var") == Some(&var) {
        body = field(&body, "body").cloned().unwrap_or(Value::Null);
        order += 1;
    }
    (order, var, body)
}

fn print_derivative(node: &Value) -> Printed {
    let (order, var, body) = derivative_parts(node);
    let var_latex = print(&var).at(Prec::Atom);
    let (top, bottom) = if order == 1 {
        (String::from("\\mathrm{d}"), format!("\\mathrm{{d}}{}", var_latex))
    } else {
        (format!("\\mathrm{{d}}^{{{}}}", order), format!("\\mathrm{{d}}{}^{{{}}}", var_latex, order))
    };
    Printed::new(format!("\\frac{{{}}}{{{}}} {}", top, bottom, operand(&body)), Prec::Product)
}

fn print_interval(node: &Value) -> Printed {
    let flags = int_field(node, "flags").unwrap_or(0);
    let left = if flags & 1 != 0 { "\\left(" } else { "\\left[" };
    let right = if flags & 2 != 0 { "\\right)" } else { "\\right]" };
    let start = field(node, "start").map(print).map(|p| p.latex).unwrap_or_default();
    let end = field(node, "end").map(print).map(|p| p.latex).unwrap_or_default();
    Printed::atom(format!("{}{}, {}{}", left, start, end, right))
}

fn print_piecewise(node: &Value) -> Printed {
    let rows: Vec<String> = list(node, "pieces").iter()
                                                .map(|piece| {
                                                    let pair = piece.as_array().map(Vec::as_slice).unwrap_or(&[]);
                                                    let value = pair.first().map(print).map(|p| p.latex).unwrap_or_default();
                                                    let condition = pair.get(1);
                                                    let when = match condition {
                                                        Some(c) if kind(c) == "BoolTrue" => String::from("\\text{otherwise}"),
                                                        Some(c) => format!("\\text{{if }} {}", print(c).latex),
                                                        None => String::new(),
                                                    };
                                                    format!("{} & {}", value, when)
                                                })
                                                .collect();
    Printed::atom(format!("\\begin{{cases}} {} \\end{{cases}}", rows.join(" \\\\ ")))
}

/// Any node this printer doesn't know (a newer symplex, say): its type as an operator name,
/// applied to its children.
fn print_unknown(node: &Value) -> Printed {
    let name = kind(node);
    let children: Vec<String> = match node {
        Value::Object(map) => children_of(map),
        _ => Vec::new(),
    };
    let name = if name.is_empty() { "unknown" } else { name.trim_end_matches('_') };
    if children.is_empty() {
        Printed::atom(format!("\\operatorname{{{}}}", name))
    } else {
        Printed::atom(format!("\\operatorname{{{}}}{}", name, paren(&children.join(", "))))
    }
}

fn children_of(map: &Map<String, Value>) -> Vec<String> {
    let mut out = Vec::new();
    for (key, value) in map {
        if key == "type" {
            continue;
        }
        match value {
            Value::Object(_) => out.push(print(value).latex),
            Value::Array(items) => out.extend(items.iter().filter(|i| i.is_object()).map(|i| print(i).latex)),
            _ => {}
        }
    }
    out
}

fn arg(node: &Value) -> Value {
    field(node, "arg").cloned().unwrap_or(Value::Null)
}

fn print(node: &Value) -> Printed {
    let k = kind(node);
    if let Some((command, _)) = unary_function(k) {
        return Printed::atom(format!("{}{}", command, paren(&print(&arg(node)).latex)));
    }
    match k {
        "Num" => {
            let (n, d) = rational(node).unwrap_or_default();
            let negative = n.starts_with('-');
            let abs = n.trim_start_matches('-');
            let body = if d == "1" { abs.to_string() } else { format!("\\frac{{{}}}{{{}}}", abs, d) };
            if negative {
                Printed::new(format!("-{}", body), Prec::Unary)
            } else if d != "1" {
                // A fraction needs parentheses as a power's base.
                Printed::new(body, Prec::Product)
            } else {
                Printed::atom(body)
            }
        }
        "Symbol" => Printed::atom(symbol_latex(text(node, "name"))),
        "PhysicalConstant" => Printed::atom(symbol_latex(text(node, "name"))),
        "Pi" => Printed::atom("\\pi"),
        "E" => Printed::atom("e"),
        "ImaginaryUnit" => Printed::atom("i"),
        "EulerGamma" => Printed::atom("\\gamma"),
        "Catalan" => Printed::atom("G"),
        "GoldenRatio" => Printed::atom("\\varphi"),
        "Infinity" => Printed::atom("\\infty"),
        "NegInfinity" => Printed::new("-\\infty", Prec::Unary),
        "ComplexInfinity" => Printed::atom("\\tilde{\\infty}"),
        "NaN" => Printed::atom("\\mathrm{NaN}"),
        "BoolTrue" => Printed::atom("\\mathrm{True}"),
        "BoolFalse" => Printed::atom("\\mathrm{False}"),
        "EmptySet" => Printed::atom("\\emptyset"),
        "UniversalSet" => Printed::atom("\\mathbb{U}"),
        "Add" => print_add(list(node, "terms")),
        "Mul" => print_mul(list(node, "factors")),
        "Pow" => {
            let base = field(node, "base").cloned().unwrap_or(Value::Null);
            let exp = field(node, "exp").cloned().unwrap_or(Value::Null);
            print_pow(&base, &exp)
        }
        "Neg" => {
            let inner = print(&field(node, "inner").cloned().unwrap_or(Value::Null));
            Printed::new(format!("-{}", inner.at(Prec::Product)), Prec::Unary)
        }
        "Exp" => Printed::new(format!("e^{{{}}}", print(&arg(node)).latex), Prec::Power),
        "Sqrt" => Printed::atom(format!("\\sqrt{{{}}}", print(&arg(node)).latex)),
        "Abs" => Printed::atom(format!("\\left|{}\\right|", print(&arg(node)).latex)),
        "Conjugate" => Printed::atom(format!("\\overline{{{}}}", print(&arg(node)).latex)),
        "Floor" => Printed::atom(format!("\\left\\lfloor {} \\right\\rfloor", print(&arg(node)).latex)),
        "Ceiling" => Printed::atom(format!("\\left\\lceil {} \\right\\rceil", print(&arg(node)).latex)),
        "Atan2" => {
            let y = field(node, "y").map(print).map(|p| p.latex).unwrap_or_default();
            let x = field(node, "x").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\operatorname{{atan2}}{}", paren(&format!("{}, {}", y, x))))
        }
        "Beta" => {
            let a = field(node, "a").map(print).map(|p| p.latex).unwrap_or_default();
            let b = field(node, "b").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\operatorname{{B}}{}", paren(&format!("{}, {}", a, b))))
        }
        "Polygamma" => {
            let n = field(node, "n").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\psi^{{({})}}{}", n, paren(&print(&arg(node)).latex)))
        }
        "KroneckerDelta" => {
            let i = field(node, "i").map(print).map(|p| p.latex).unwrap_or_default();
            let j = field(node, "j").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\delta_{{{} {}}}", i, j))
        }
        "Min" => Printed::atom(format!("\\min{}", paren(&args_latex(list(node, "args"))))),
        "Max" => Printed::atom(format!("\\max{}", paren(&args_latex(list(node, "args"))))),
        "Gt" => print_relation(node, ">"),
        "Ge" => print_relation(node, "\\geq"),
        "Lt" => print_relation(node, "<"),
        "Le" => print_relation(node, "\\leq"),
        "Eq_" | "Eq" => print_relation(node, "="),
        "Ne" => print_relation(node, "\\neq"),
        "And" => Printed::new(list(node, "args").iter()
                                                .map(|a| print(a).at(Prec::Relation))
                                                .collect::<Vec<String>>()
                                                .join(" \\land "),
                              Prec::Relation),
        "Or" => Printed::new(list(node, "args").iter()
                                               .map(|a| print(a).at(Prec::Relation))
                                               .collect::<Vec<String>>()
                                               .join(" \\lor "),
                             Prec::Relation),
        "Not" => Printed::new(format!("\\neg {}", print(&arg(node)).at(Prec::Atom)), Prec::Unary),
        "Piecewise" => print_piecewise(node),
        "Apply" => {
            let name = function_name_latex(text(node, "name"));
            Printed::atom(format!("{}{}", name, paren(&args_latex(list(node, "args")))))
        }
        "Derivative" => print_derivative(node),
        "Integral" => {
            let body = field(node, "body").map(operand).unwrap_or_default();
            let var = field(node, "var").map(differential).unwrap_or_default();
            Printed::new(format!("\\int {} \\, {}", body, var), Prec::Product)
        }
        "DefiniteIntegral" => {
            let body = field(node, "body").map(operand).unwrap_or_default();
            let var = field(node, "var").map(differential).unwrap_or_default();
            let lower = field(node, "lower").map(print).map(|p| p.latex).unwrap_or_default();
            let upper = field(node, "upper").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::new(format!("\\int_{{{}}}^{{{}}} {} \\, {}", lower, upper, body, var), Prec::Product)
        }
        "Sum" => print_bounded(node, "\\sum"),
        "Product_" | "Product" => print_bounded(node, "\\prod"),
        "Limit" => {
            let var = field(node, "var").map(print).map(|p| p.latex).unwrap_or_default();
            let point = field(node, "point").map(print).map(|p| p.latex).unwrap_or_default();
            let body = field(node, "body").map(operand).unwrap_or_default();
            Printed::new(format!("\\lim_{{{} \\to {}}} {}", var, point, body), Prec::Product)
        }
        "Series" => {
            // An expansion symplex couldn't establish: the body with its remainder term.
            let body = field(node, "body").map(print).map(|p| p.at(Prec::Sum)).unwrap_or_default();
            let var = field(node, "var").cloned().unwrap_or(Value::Null);
            let point = field(node, "point").cloned().unwrap_or(Value::Null);
            let order = field(node, "order").map(print).map(|p| p.latex).unwrap_or_default();
            let about = if rational(&point).is_some_and(|(n, _)| n == "0") {
                print(&var).at(Prec::Atom)
            } else {
                let shifted = serde_json::json!({ "type": "Add", "terms": [var, { "type": "Neg", "inner": point }] });
                paren(&print(&shifted).latex)
            };
            Printed::new(format!("{} + O{}", body, paren(&format!("{}^{{{}}}", about, order))), Prec::Sum)
        }
        "LaplaceTransform" => {
            let body = field(node, "body").map(print).map(|p| p.latex).unwrap_or_default();
            let t = field(node, "t").map(print).map(|p| p.latex).unwrap_or_default();
            let s = field(node, "s").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\mathcal{{L}}_{{{}}}\\left[{}\\right]{}", t, body, paren(&s)))
        }
        "InverseLaplaceTransform" => {
            let body = field(node, "body").map(print).map(|p| p.latex).unwrap_or_default();
            let t = field(node, "t").map(print).map(|p| p.latex).unwrap_or_default();
            let s = field(node, "s").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\mathcal{{L}}^{{-1}}_{{{}}}\\left[{}\\right]{}", s, body, paren(&t)))
        }
        "Residue" => {
            let var = field(node, "var").map(print).map(|p| p.latex).unwrap_or_default();
            let point = field(node, "point").map(print).map(|p| p.latex).unwrap_or_default();
            let body = field(node, "body").map(operand).unwrap_or_default();
            Printed::new(format!("\\operatorname*{{Res}}_{{{} = {}}} {}", var, point, body), Prec::Product)
        }
        "Subs" => {
            let var = field(node, "var").map(print).map(|p| p.latex).unwrap_or_default();
            let point = field(node, "point").map(print).map(|p| p.latex).unwrap_or_default();
            let body = field(node, "body").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\left. {} \\right|_{{{} = {}}}", body, var, point))
        }
        "Interval" => print_interval(node),
        "FiniteSet" => Printed::atom(format!("\\left\\{{{}\\right\\}}", args_latex(list(node, "elements")))),
        "SetUnion" => Printed::new(list(node, "sets").iter()
                                                     .map(|s| print(s).latex)
                                                     .collect::<Vec<String>>()
                                                     .join(" \\cup "),
                                   Prec::Sum),
        "SetIntersection" => Printed::new(list(node, "sets").iter()
                                                            .map(|s| print(s).latex)
                                                            .collect::<Vec<String>>()
                                                            .join(" \\cap "),
                                          Prec::Sum),
        "SetComplement" => {
            let universe = field(node, "universe").map(print).map(|p| p.latex).unwrap_or_default();
            let set = field(node, "set").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::new(format!("{} \\setminus {}", universe, set), Prec::Sum)
        }
        "ImageSet" => {
            let var = field(node, "var").map(print).map(|p| p.latex).unwrap_or_default();
            let body = field(node, "body").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\left\\{{{} \\mid {}\\right\\}}", body, var))
        }
        "ConditionSet" => {
            let var = field(node, "var").map(print).map(|p| p.latex).unwrap_or_default();
            let condition = field(node, "condition").map(print).map(|p| p.latex).unwrap_or_default();
            Printed::atom(format!("\\left\\{{{} \\mid {}\\right\\}}", var, condition))
        }
        "RootOf" => {
            let poly = field(node, "poly").map(print).map(|p| p.latex).unwrap_or_default();
            let index = field(node, "index").map(|i| match i {
                                                Value::Object(_) => print(i).latex,
                                                other => other.to_string().trim_matches('"').to_string(),
                                            })
                                            .unwrap_or_default();
            Printed::atom(format!("\\operatorname{{RootOf}}{}", paren(&format!("{}, {}", poly, index))))
        }
        _ => print_unknown(node),
    }
}

/// LaTeX for an expression tree in symplex's serialized form (`{"type": "Add", "terms": […]}`).
pub fn tree_to_latex(tree: &Value) -> String {
    print(tree).latex
}
