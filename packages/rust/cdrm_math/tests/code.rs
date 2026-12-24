//! Exact fractions, and Python, NumPy and Rust code from expressions.

use std::process::Command;

use rhai::{Dynamic, Engine};

fn engine() -> Engine {
    let mut engine = Engine::new();
    cdrm_math::register(&mut engine);
    engine
}

fn text(script: &str) -> String {
    engine().eval::<Dynamic>(script).unwrap_or_else(|e| panic!("{script}\n{e}")).to_string()
}

fn code(script: &str) -> String {
    engine().eval::<cdrm_math::Code>(script).unwrap_or_else(|e| panic!("{script}\n{e}")).source
}

fn error(script: &str) -> String {
    match engine().eval::<Dynamic>(script) {
        Ok(v) => panic!("{script} should fail, got {v}"),
        Err(e) => e.to_string(),
    }
}

fn yes(script: &str) {
    assert!(engine().eval::<bool>(script).unwrap_or_else(|e| panic!("{script}\n{e}")), "{script}");
}

#[test]
fn fractions_are_exact() {
    yes("rational(1, 3) + rational(1, 6) == rational(1, 2)");
    yes("rational(0.1) == rational(1, 10)");
    yes(r#"rational("0.1") == rational(1, 10)"#);
    yes(r#"rational("1/3") == rational(1, 3)"#);
    yes(r#"rational("0.5/1.5") == rational(1, 3)"#);
    yes(r#"rational("-2.5e-3") == rational(-1, 400)"#);
    yes(r#"rational("2e3") == rational(2000)"#);
    yes("rational(6, 4).numerator() == rational(3)");
    yes("rational(6, 4).denominator() == rational(2)");
    yes(r#"(expr("x") / expr("y")).denominator() == sym("y")"#);
    assert_eq!(text("rational(6, 4).to_string()"), "3/2");
}

#[test]
fn fractions_explain_mistakes() {
    assert!(error("rational(1, 0)").contains("denominator is zero"));
    assert!(error(r#"rational("1/0")"#).contains("denominator is zero"));
    assert!(error(r#"rational("a third")"#).contains("rational(1, 3)"));
}

#[test]
fn writes_expressions() {
    assert_eq!(code(r#"expr("sin(x)").to_numpy()"#), "numpy.sin(x)");
    assert_eq!(code(r#"expr("sin(x)").to_python()"#), "math.sin(x)");
    assert_eq!(text(r#""slope: " + expr("sin(x)").to_numpy()"#), "slope: numpy.sin(x)");
}

#[test]
fn numpy_falls_back_to_plain_python() {
    let both = code(r#"expr("gamma(x) + sin(x)").to_numpy()"#);
    assert!(both.contains("math.gamma") && both.contains("math.sin") && !both.contains("numpy"), "{both}");
    let function = code(r#"expr("gamma(x)").to_numpy_fn("g")"#);
    assert!(function.starts_with("import math\n\n\n# NumPy has no version of a function used here, so this takes one number at a time.\ndef g(x):"),
            "{function}");
    assert!(!code(r#"expr("gamma(x)").to_python_fn("g")"#).contains('#'));
}

#[test]
fn writes_functions() {
    assert_eq!(code(r#"expr("exp(x)").to_numpy_fn("g")"#), "import numpy\n\n\ndef g(x):\n    return numpy.exp(x)\n");
    assert!(code(r#"expr("x^2").to_numpy_fn("g")"#).starts_with("def g(x):"));
    assert!(code(r#"expr("x*t").to_numpy_fn()"#).contains("def f(t, x):"));
    assert!(code(r#"expr("x*t").to_numpy_fn("wave", ["x", "t"])"#).contains("def wave(x, t):"));
    let rust = code(r#"expr("x*t").to_rust_fn("wave", [sym("t"), sym("x")])"#);
    assert!(rust.contains("pub fn wave(t: f64, x: f64) -> f64"), "{rust}");
}

#[test]
fn an_argument_called_t0_is_kept() {
    let function = code(r#"expr("sin(x)^2 + sin(x)*t0").to_python_fn("f", ["x", "t0"])"#);
    assert!(function.contains("def f(x, t0):") && !function.contains("    t0 ="), "{function}");
    assert!(function.contains("part0 = math.sin(x)"), "{function}");
}

#[test]
fn explains_what_cannot_be_written() {
    let e = error(r#"expr("lambda + 1").to_python()"#);
    assert!(e.contains("lambda") && e.contains(r#"subs("lambda", sym("lam"))"#), "{e}");
    let e = error(r#"expr("x").to_python_fn("my func")"#);
    assert!(e.contains("my_func"), "{e}");
    let e = error(r#"expr("x*y").to_numpy_fn("f", ["x"])"#);
    assert!(e.contains("also depends on y"), "{e}");
    let e = error(r#"expr("x").to_numpy_fn("f", ["x", "x"])"#);
    assert!(e.contains("listed twice"), "{e}");
    let e = error(r#"expr("digamma(x)").to_numpy()"#);
    assert!(e.contains("Couldn't write"), "{e}");
}

/// Runs the generated Python and compares it with the expression's own value.
#[test]
fn generated_python_gives_the_same_values() {
    let has = |module: &str| Command::new("python3").args(["-c", &format!("import {module}")]).output().is_ok_and(|o| o.status.success());
    if !has("math") {
        return;
    }
    let numpy = has("numpy");
    let mut script = String::new();
    let mut expected = Vec::new();
    for (i, source) in ["x^2*sin(x)", "exp(-x)/(1 + x)", "gamma(x) + 1/3", "sqrt(x) + ln(x)", "sin(x)^2 + sin(x)*x"].iter().enumerate() {
        let export = if numpy { "to_numpy_fn" } else { "to_python_fn" };
        script += &code(&format!(r#"expr("{source}").{export}("f{i}")"#));
        script += &format!("\nprint(repr(float(f{i}(1.7))))\n");
        expected.push(engine().eval::<f64>(&format!(r#"expr("{source}").value(#{{ x: 1.7 }})"#)).unwrap());
    }
    let output = Command::new("python3").args(["-c", &script]).output().unwrap();
    assert!(output.status.success(), "{script}\n{}", String::from_utf8_lossy(&output.stderr));
    let printed: Vec<f64> = String::from_utf8_lossy(&output.stdout).lines().map(|l| l.parse().unwrap()).collect();
    assert_eq!(printed.len(), expected.len());
    for (got, wanted) in printed.iter().zip(&expected) {
        assert!((got - wanted).abs() < 1e-9, "{got} != {wanted}\n{script}");
    }
}
