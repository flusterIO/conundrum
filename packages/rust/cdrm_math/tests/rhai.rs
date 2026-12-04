//! The Rhai API end to end. Results are checked numerically where symplex's exact form could
//! change between versions.

use rhai::{Array, Dynamic, Engine, FLOAT};

fn engine() -> Engine {
    let mut engine = Engine::new();
    cdrm_math::register(&mut engine);
    engine
}

fn float(script: &str) -> FLOAT {
    engine().eval::<FLOAT>(script).unwrap_or_else(|e| panic!("{script}\n{e}"))
}

fn close(script: &str, expected: FLOAT) {
    let v = float(script);
    assert!((v - expected).abs() < 1e-9, "{script}: {v} != {expected}");
}

fn error(script: &str) -> String {
    match engine().eval::<Dynamic>(script) {
        Ok(v) => panic!("{script} should fail, got {v}"),
        Err(e) => e.to_string(),
    }
}

fn latex(script: &str) -> String {
    let s = engine().eval::<String>(script).unwrap_or_else(|e| panic!("{script}\n{e}"));
    ratex_parser::parse(&s).unwrap_or_else(|e| panic!("{script} printed `{s}`, which RaTeX can't parse: {e:?}"));
    s
}

#[test]
fn building_and_arithmetic() {
    close(r#"(expr("x^2") + 1).value(#{ x: 3 })"#, 10.0);
    close(r#"let x = sym("x"); (2 * x ** 3 - x / 4).value(#{ x: 2.0 })"#, 15.5);
    close(r#"(expr(1) / 3 * 3).value()"#, 1.0);
    close(r#"let s = syms("a b, c"); (s[0] * s[1] + s[2]).value(#{ a: 2, b: 3, c: 4 })"#, 10.0);
    close(r#"(-expr("pi")).value()"#, -std::f64::consts::PI);
    close(r#"expr("2x + 1").value(#{ x: 1 })"#, 3.0); // implicit multiplication
}

#[test]
fn calculus() {
    close(r#"expr("x^3").diff("x").value(#{ x: 2 })"#, 12.0);
    close(r#"expr("x^3").diff("x", 2).value(#{ x: 2 })"#, 12.0);
    close(r#"expr("sin(x)").diff(sym("x")).value(#{ x: 0 })"#, 1.0);
    close(r#"expr("x^2").integrate("x", 0, 1).value()"#, 1.0 / 3.0);
    close(r#"expr("x^2").integrate("x").value(#{ x: 3 })"#, 9.0);
    close(r#"expr("sin(x)/x").limit("x", 0).value()"#, 1.0);
}

#[test]
fn taylor_series() {
    let s = latex(r#"expr("sin(x)").taylor("x", 0, 6).latex()"#);
    assert!(s.contains("x^{3}") && s.contains("x^{5}"), "{s}");
    let s = latex(r#"expr("exp(x)").series("x", 0, 3).latex()"#);
    assert!(s.contains("x^{2}"), "{s}");
}

#[test]
fn algebra() {
    let roots = engine().eval::<Array>(r#"expr("x^2 - 4").solve("x")"#).unwrap();
    let mut values: Vec<f64> = roots.into_iter()
                                    .map(|r| r.cast::<cdrm_math::Expr>().value().unwrap())
                                    .collect();
    values.sort_by(f64::total_cmp);
    assert_eq!(values, vec![-2.0, 2.0]);
    close(r#"expr("(x + 1)^2").expand().subs("x", 2).value()"#, 9.0);
    close(r#"expr("x^2 - 1").factor().value(#{ x: 3 })"#, 8.0);
    close(r#"expr("x*y").subs(#{ x: 2, y: "t^2" }).value(#{ t: 3 })"#, 18.0);
    assert_eq!(engine().eval::<i64>(r#"expr("x*y + z").free_symbols().len()"#).unwrap(), 3);
}

#[test]
fn numeric_functions() {
    close(r#"expr("x^2 + 1").lambdify().at(2.0)"#, 5.0);
    close(r#"expr("x - y").lambdify(["y", "x"]).at(1, 5)"#, 4.0);
    let values = engine().eval::<Array>(r#"expr("2x").lambdify("x").at([0.0, 1.0, 2.5])"#).unwrap();
    let values: Vec<f64> = values.into_iter().map(|v| v.as_float().unwrap()).collect();
    assert_eq!(values, vec![0.0, 2.0, 5.0]);
    let values = engine().eval::<Array>(r#"expr("x*y").lambdify(["x", "y"]).at([1, 2], [3, 4])"#).unwrap();
    assert_eq!(values.len(), 2);
}

#[test]
fn latex_output() {
    assert_eq!(latex(r#"expr("x^2").latex()"#), "x^{2}");
    latex(r#"expr("sin(x)^2 + sqrt(x)/2").latex()"#);
    latex(r#"expr("x^2 * exp(-x)").integrate("x").latex()"#);
}

#[test]
fn descriptive_errors() {
    let e = error(r#"expr("x^2 +")"#);
    assert!(e.contains("Couldn't parse `x^2 +`"), "{e}");
    let e = error(r#"expr("(x + 1")"#);
    assert!(e.contains("parentheses don't match"), "{e}");
    let e = error(r#"expr("x = 2")"#);
    assert!(e.contains("Hint"), "{e}");
    let e = error(r#"expr("x + y").value(#{ x: 1 })"#);
    assert!(e.contains("Couldn't evaluate"), "{e}");
    let e = error(r#"expr("x").diff(3)"#);
    assert!(e.contains("must be a symbol"), "{e}");
    let e = error(r#"expr("x").diff(expr("2x"))"#);
    assert!(e.contains("isn't a symbol"), "{e}");
    let e = error(r#"expr("x*y").lambdify("x")"#);
    assert!(e.contains("also depends on y"), "{e}");
    let e = error(r#"expr("x").lambdify().at(1, 2)"#);
    assert!(e.contains("takes 1 value(s), but got 2"), "{e}");
    let e = error(r#"expr("x").lambdify().at([1, 2], 3)"#);
    assert!(e.contains("not a mix"), "{e}");
    let e = error(r#"expr("x") / 0"#);
    assert!(e.contains("division by zero"), "{e}");
    let e = error(r#"expr("sin(x)").taylor("x", 0, 0)"#);
    assert!(e.contains("order must be at least 1"), "{e}");
}
