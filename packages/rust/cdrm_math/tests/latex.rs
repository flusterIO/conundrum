//! The LaTeX printer, tested on expression trees in symplex's serialized form.
//!
//! Every case checks the exact output and that RaTeX (the KaTeX-compatible parser Conundrum uses
//! to draw math in the terminal) parses it, so nothing the printer writes can fail to render.
//! A randomized test then prints thousands of generated trees, covering every node kind and
//! nesting, and checks each one parses.

use cdrm_math::latex::tree_to_latex;
use serde_json::{Value, json};

// MARK: Tree builders

fn int(n: i64) -> Value {
    json!({ "type": "Num", "numer": n.to_string(), "denom": "1" })
}
fn frac(n: i64, d: i64) -> Value {
    json!({ "type": "Num", "numer": n.to_string(), "denom": d.to_string() })
}
fn sym(name: &str) -> Value {
    json!({ "type": "Symbol", "name": name })
}
fn unit(kind: &str) -> Value {
    json!({ "type": kind })
}
fn add(terms: Vec<Value>) -> Value {
    json!({ "type": "Add", "terms": terms })
}
fn mul(factors: Vec<Value>) -> Value {
    json!({ "type": "Mul", "factors": factors })
}
fn pow(base: Value, exp: Value) -> Value {
    json!({ "type": "Pow", "base": base, "exp": exp })
}
fn neg(inner: Value) -> Value {
    json!({ "type": "Neg", "inner": inner })
}
fn f1(kind: &str, arg: Value) -> Value {
    json!({ "type": kind, "arg": arg })
}
fn x() -> Value {
    sym("x")
}
fn y() -> Value {
    sym("y")
}

/// Asserts RaTeX parses `latex`, with the error and the LaTeX on failure.
fn assert_parses(latex: &str) {
    if let Err(e) = ratex_parser::parse(latex) {
        panic!("RaTeX couldn't parse {:?}: {:?}", latex, e);
    }
}

/// Prints `tree`, checks the output is `expected` and that RaTeX parses it.
fn check(tree: Value, expected: &str) {
    let latex = tree_to_latex(&tree);
    assert_eq!(latex, expected, "for tree {}", tree);
    assert_parses(&latex);
}

// MARK: Numbers, symbols and constants

#[test]
fn numbers() {
    check(int(0), "0");
    check(int(42), "42");
    check(int(-7), "-7");
    check(frac(1, 2), "\\frac{1}{2}");
    check(frac(-3, 4), "-\\frac{3}{4}");
    check(json!({ "type": "Num", "numer": "123456789012345678901234567890", "denom": "1" }),
          "123456789012345678901234567890");
}

#[test]
fn symbols() {
    check(x(), "x");
    check(sym("theta"), "\\theta");
    check(sym("Delta"), "\\Delta");
    check(sym("x_1"), "x_{1}");
    check(sym("x1"), "x_{1}");
    check(sym("v_max"), "v_{\\mathrm{max}}");
    check(sym("omega_0"), "\\omega_{0}");
    check(sym("T_i_j"), "T_{i,j}");
    check(sym("xdot"), "\\dot{x}");
    check(sym("thetaddot"), "\\ddot{\\theta}");
    check(sym("phat"), "\\hat{p}");
    check(sym("rvec"), "\\vec{r}");
    check(sym("hbar"), "\\hbar");
    check(sym("mass"), "\\mathit{mass}");
}

#[test]
fn constants() {
    check(unit("Pi"), "\\pi");
    check(unit("E"), "e");
    check(unit("ImaginaryUnit"), "i");
    check(unit("EulerGamma"), "\\gamma");
    check(unit("GoldenRatio"), "\\varphi");
    check(unit("Infinity"), "\\infty");
    check(unit("NegInfinity"), "-\\infty");
    check(unit("ComplexInfinity"), "\\tilde{\\infty}");
    check(unit("NaN"), "\\mathrm{NaN}");
    check(json!({ "type": "PhysicalConstant", "name": "c", "value": int(299792458) }), "c");
}

// MARK: Arithmetic

#[test]
fn sums_are_ordered_by_degree_with_subtraction() {
    // 1 + 2x + x^2 → x^2 + 2x + 1
    check(add(vec![int(1), mul(vec![int(2), x()]), pow(x(), int(2))]), "x^{2} + 2 x + 1");
    // x - 1
    check(add(vec![x(), int(-1)]), "x - 1");
    // -3x + y: the first term keeps its sign
    check(add(vec![mul(vec![int(-3), x()]), y()]), "-3 x + y");
    // x - y written as x + (-1)y
    check(add(vec![x(), mul(vec![int(-1), y()])]), "x - y");
    // x + (-y)
    check(add(vec![x(), neg(y())]), "x - y");
    // x - 1/2
    check(add(vec![x(), frac(-1, 2)]), "x - \\frac{1}{2}");
}

#[test]
fn products_and_fractions() {
    check(mul(vec![int(2), x(), y()]), "2 x y");
    check(mul(vec![int(-1), x()]), "-x");
    check(mul(vec![frac(1, 2), x()]), "\\frac{x}{2}");
    check(mul(vec![frac(3, 4), x(), y()]), "\\frac{3 x y}{4}");
    check(mul(vec![x(), pow(y(), int(-1))]), "\\frac{x}{y}");
    check(mul(vec![x(), pow(y(), int(-2))]), "\\frac{x}{y^{2}}");
    check(mul(vec![int(2), pow(x(), int(-1))]), "\\frac{2}{x}");
    check(mul(vec![frac(-1, 2), pow(x(), int(-1))]), "-\\frac{1}{2 x}");
    // Sums are parenthesized as factors.
    check(mul(vec![int(3), add(vec![x(), int(1)])]), "3 \\left(x + 1\\right)");
    check(mul(vec![add(vec![x(), int(1)]), add(vec![x(), int(-1)])]),
          "\\left(x + 1\\right) \\left(x - 1\\right)");
    // A number after a factor is separated with \cdot.
    check(mul(vec![x(), pow(int(2), x())]), "x \\cdot 2^{x}");
}

#[test]
fn powers_and_roots() {
    check(pow(x(), int(2)), "x^{2}");
    check(pow(x(), add(vec![y(), int(1)])), "x^{y + 1}");
    check(pow(add(vec![x(), int(1)]), int(2)), "\\left(x + 1\\right)^{2}");
    check(pow(mul(vec![int(2), x()]), int(3)), "\\left(2 x\\right)^{3}");
    check(pow(pow(x(), int(2)), int(3)), "\\left(x^{2}\\right)^{3}");
    check(pow(int(-2), x()), "\\left(-2\\right)^{x}");
    check(pow(frac(1, 2), x()), "\\left(\\frac{1}{2}\\right)^{x}");
    check(pow(x(), frac(1, 2)), "\\sqrt{x}");
    check(pow(x(), frac(1, 3)), "\\sqrt[3]{x}");
    check(pow(x(), int(-1)), "\\frac{1}{x}");
    check(pow(x(), int(-3)), "\\frac{1}{x^{3}}");
    check(pow(x(), frac(2, 3)), "x^{\\frac{2}{3}}");
    check(pow(unit("E"), x()), "e^{x}");
    check(pow(sym("theta"), int(2)), "\\theta^{2}");
}

#[test]
fn negation() {
    check(neg(x()), "-x");
    check(neg(add(vec![x(), int(1)])), "-\\left(x + 1\\right)");
    check(pow(neg(x()), int(2)), "\\left(-x\\right)^{2}");
}

// MARK: Functions

#[test]
fn elementary_functions() {
    check(f1("Sin", x()), "\\sin\\left(x\\right)");
    check(f1("Cos", mul(vec![int(2), x()])), "\\cos\\left(2 x\\right)");
    check(f1("Atan", x()), "\\arctan\\left(x\\right)");
    check(f1("Asinh", x()), "\\operatorname{arsinh}\\left(x\\right)");
    check(f1("Ln", x()), "\\ln\\left(x\\right)");
    check(f1("Exp", x()), "e^{x}");
    check(f1("Exp", neg(pow(x(), int(2)))), "e^{-x^{2}}");
    check(f1("Sqrt", add(vec![x(), int(1)])), "\\sqrt{x + 1}");
    check(f1("Abs", x()), "\\left|x\\right|");
    check(f1("Floor", x()), "\\left\\lfloor x \\right\\rfloor");
    check(f1("Ceiling", x()), "\\left\\lceil x \\right\\rceil");
    check(f1("Conjugate", sym("z")), "\\overline{z}");
    check(f1("Gamma", x()), "\\Gamma\\left(x\\right)");
    check(f1("Erf", x()), "\\operatorname{erf}\\left(x\\right)");
    check(f1("DiracDelta", x()), "\\delta\\left(x\\right)");
    check(f1("Zeta", sym("s")), "\\zeta\\left(s\\right)");
}

#[test]
fn powers_of_trig_functions_go_on_the_name() {
    check(pow(f1("Sin", x()), int(2)), "\\sin^{2}\\left(x\\right)");
    check(add(vec![pow(f1("Sin", x()), int(2)), pow(f1("Cos", x()), int(2))]),
          "\\sin^{2}\\left(x\\right) + \\cos^{2}\\left(x\\right)");
    // Not for inverse functions or non-integer powers.
    check(pow(f1("Asin", x()), int(2)), "\\arcsin\\left(x\\right)^{2}");
    check(pow(f1("Sin", x()), frac(3, 2)), "\\sin\\left(x\\right)^{\\frac{3}{2}}");
}

#[test]
fn multi_argument_functions() {
    check(json!({ "type": "Atan2", "y": y(), "x": x() }), "\\operatorname{atan2}\\left(y, x\\right)");
    check(json!({ "type": "Beta", "a": sym("a"), "b": sym("b") }), "\\operatorname{B}\\left(a, b\\right)");
    check(json!({ "type": "Polygamma", "n": int(1), "arg": x() }), "\\psi^{(1)}\\left(x\\right)");
    check(json!({ "type": "KroneckerDelta", "i": sym("i"), "j": sym("j") }), "\\delta_{i j}");
    check(json!({ "type": "Min", "args": [x(), y()] }), "\\min\\left(x, y\\right)");
    check(json!({ "type": "Apply", "name": "f", "args": [x()] }), "f\\left(x\\right)");
    check(json!({ "type": "Apply", "name": "psi", "args": [x(), sym("t")] }), "\\psi\\left(x, t\\right)");
    check(json!({ "type": "Apply", "name": "energy", "args": [sym("p")] }),
          "\\operatorname{energy}\\left(p\\right)");
}

// MARK: Calculus

#[test]
fn derivatives() {
    let f = json!({ "type": "Apply", "name": "f", "args": [x()] });
    check(json!({ "type": "Derivative", "body": f, "var": x() }),
          "\\frac{\\mathrm{d}}{\\mathrm{d}x} f\\left(x\\right)");
    let second = json!({ "type": "Derivative", "body": { "type": "Derivative", "body": f, "var": x() }, "var": x() });
    check(second, "\\frac{\\mathrm{d}^{2}}{\\mathrm{d}x^{2}} f\\left(x\\right)");
    check(json!({ "type": "Derivative", "body": add(vec![x(), y()]), "var": sym("t") }),
          "\\frac{\\mathrm{d}}{\\mathrm{d}t} \\left(x + y\\right)");
}

#[test]
fn integrals() {
    check(json!({ "type": "Integral", "body": f1("Exp", neg(pow(x(), int(2)))), "var": x() }),
          "\\int e^{-x^{2}} \\, \\mathrm{d}x");
    check(json!({ "type": "Integral", "body": add(vec![x(), int(1)]), "var": x() }),
          "\\int \\left(x + 1\\right) \\, \\mathrm{d}x");
    check(json!({ "type": "DefiniteIntegral", "body": pow(x(), int(2)), "var": x(),
                  "lower": int(0), "upper": int(1) }),
          "\\int_{0}^{1} x^{2} \\, \\mathrm{d}x");
    check(json!({ "type": "DefiniteIntegral", "body": f1("Exp", neg(x())), "var": x(),
                  "lower": int(0), "upper": unit("Infinity") }),
          "\\int_{0}^{\\infty} e^{-x} \\, \\mathrm{d}x");
}

#[test]
fn sums_products_limits() {
    check(json!({ "type": "Sum", "body": pow(sym("k"), int(-2)), "var": sym("k"),
                  "lower": int(1), "upper": unit("Infinity") }),
          "\\sum_{k = 1}^{\\infty} \\frac{1}{k^{2}}");
    check(json!({ "type": "Product_", "body": sym("k"), "var": sym("k"), "lower": int(1), "upper": sym("n") }),
          "\\prod_{k = 1}^{n} k");
    check(json!({ "type": "Limit", "body": mul(vec![f1("Sin", x()), pow(x(), int(-1))]), "var": x(), "point": int(0) }),
          "\\lim_{x \\to 0} \\frac{\\sin\\left(x\\right)}{x}");
    check(json!({ "type": "Series", "body": add(vec![int(1), x()]), "var": x(), "point": int(0), "order": int(2) }),
          "x + 1 + O\\left(x^{2}\\right)");
    check(json!({ "type": "Series", "body": x(), "var": x(), "point": int(1), "order": int(3) }),
          "x + O\\left(\\left(x - 1\\right)^{3}\\right)");
    check(json!({ "type": "Subs", "body": pow(x(), int(2)), "var": x(), "point": int(3) }),
          "\\left. x^{2} \\right|_{x = 3}");
}

#[test]
fn transforms() {
    check(json!({ "type": "LaplaceTransform", "body": f1("Sin", sym("t")), "t": sym("t"), "s": sym("s") }),
          "\\mathcal{L}_{t}\\left[\\sin\\left(t\\right)\\right]\\left(s\\right)");
    check(json!({ "type": "InverseLaplaceTransform", "body": pow(sym("s"), int(-1)), "s": sym("s"), "t": sym("t") }),
          "\\mathcal{L}^{-1}_{s}\\left[\\frac{1}{s}\\right]\\left(t\\right)");
}

// MARK: Relations, logic and sets

#[test]
fn relations_and_logic() {
    check(json!({ "type": "Eq_", "lhs": y(), "rhs": add(vec![x(), int(1)]) }), "y = x + 1");
    check(json!({ "type": "Gt", "lhs": x(), "rhs": int(0) }), "x > 0");
    check(json!({ "type": "Ge", "lhs": x(), "rhs": int(0) }), "x \\geq 0");
    check(json!({ "type": "Ne", "lhs": x(), "rhs": int(0) }), "x \\neq 0");
    check(json!({ "type": "And", "args": [
              { "type": "Gt", "lhs": x(), "rhs": int(0) },
              { "type": "Gt", "lhs": int(1), "rhs": x() } ] }),
          "x > 0 \\land 1 > x");
    check(json!({ "type": "Not", "arg": unit("BoolTrue") }), "\\neg \\mathrm{True}");
}

#[test]
fn piecewise() {
    check(json!({ "type": "Piecewise", "pieces": [
              [x(), { "type": "Ge", "lhs": x(), "rhs": int(0) }],
              [neg(x()), unit("BoolTrue")] ] }),
          "\\begin{cases} x & \\text{if } x \\geq 0 \\\\ -x & \\text{otherwise} \\end{cases}");
}

#[test]
fn sets() {
    check(json!({ "type": "Interval", "start": int(0), "end": int(1), "flags": 0 }), "\\left[0, 1\\right]");
    check(json!({ "type": "Interval", "start": int(0), "end": unit("Infinity"), "flags": 3 }),
          "\\left(0, \\infty\\right)");
    check(json!({ "type": "Interval", "start": int(0), "end": int(1), "flags": 2 }), "\\left[0, 1\\right)");
    check(json!({ "type": "FiniteSet", "elements": [int(-2), int(2)] }), "\\left\\{-2, 2\\right\\}");
    check(unit("EmptySet"), "\\emptyset");
    check(json!({ "type": "SetUnion", "sets": [
              { "type": "FiniteSet", "elements": [int(1)] },
              { "type": "FiniteSet", "elements": [int(2)] } ] }),
          "\\left\\{1\\right\\} \\cup \\left\\{2\\right\\}");
    check(json!({ "type": "ImageSet", "var": sym("n"), "body": mul(vec![int(2), sym("n"), unit("Pi")]) }),
          "\\left\\{2 n \\pi \\mid n\\right\\}");
}

#[test]
fn unknown_nodes_print_as_operators() {
    check(json!({ "type": "Hypergeometric", "a": x(), "b": y() }),
          "\\operatorname{Hypergeometric}\\left(x, y\\right)");
    check(json!({ "type": "SomethingNew" }), "\\operatorname{SomethingNew}");
}

// MARK: Physics-flavoured examples

#[test]
fn physics_examples() {
    // E = m c^2
    check(json!({ "type": "Eq_", "lhs": sym("E"), "rhs": mul(vec![sym("m"), pow(sym("c"), int(2))]) }),
          "E = m c^{2}");
    // Kinetic energy: m v^2 / 2
    check(mul(vec![frac(1, 2), sym("m"), pow(sym("v"), int(2))]), "\\frac{m v^{2}}{2}");
    // Damped oscillator: A e^{-γ t} cos(ω t + φ)
    check(mul(vec![sym("A"),
                   f1("Exp", mul(vec![int(-1), sym("gamma"), sym("t")])),
                   f1("Cos", add(vec![mul(vec![sym("omega"), sym("t")]), sym("phi")]))]),
          "A e^{-\\gamma t} \\cos\\left(\\omega t + \\phi\\right)");
    // Gaussian: e^{-x^2/(2σ^2)} / (σ √(2π))
    check(mul(vec![pow(mul(vec![sym("sigma"), pow(mul(vec![int(2), unit("Pi")]), frac(1, 2))]), int(-1)),
                   f1("Exp", mul(vec![frac(-1, 2), pow(x(), int(2)), pow(sym("sigma"), int(-2))]))]),
          "\\frac{e^{-\\frac{x^{2}}{2 \\sigma^{2}}}}{\\sigma \\sqrt{2 \\pi}}");
    // Schwarzschild factor: 1 - 2GM/(r c^2)
    check(add(vec![int(1),
                   mul(vec![int(-2), sym("G"), sym("M"), pow(sym("r"), int(-1)), pow(sym("c"), int(-2))])]),
          "1 - \\frac{2 G M}{r c^{2}}");
}

// MARK: Generated trees

/// A small deterministic generator (no external RNG crate).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const UNARY: &[&str] = &["Sin", "Cos", "Tan", "Asin", "Acos", "Atan", "Sinh", "Cosh", "Tanh", "Asinh", "Acosh",
                         "Atanh", "Exp", "Ln", "Sqrt", "Abs", "Sign", "Heaviside", "DiracDelta", "Gamma",
                         "LogGamma", "Digamma", "Erf", "Erfc", "LambertW", "Re", "Im", "Conjugate", "Arg", "Si",
                         "Ci", "Ei", "Li", "Zeta", "Floor", "Ceiling", "Not"];
const ATOMS: &[&str] = &["Pi", "E", "ImaginaryUnit", "EulerGamma", "Catalan", "GoldenRatio", "Infinity",
                         "NegInfinity", "ComplexInfinity", "NaN", "BoolTrue", "BoolFalse", "EmptySet",
                         "UniversalSet"];
const NAMES: &[&str] = &["x", "y", "t", "theta", "omega_0", "v_max", "xdot", "Psi", "hbar", "mass", "x2"];

fn random_tree(rng: &mut Lcg, depth: u32) -> Value {
    if depth == 0 || rng.below(5) == 0 {
        return match rng.below(4) {
            0 => int(rng.below(200) as i64 - 100),
            1 => frac(rng.below(19) as i64 - 9, rng.below(8) as i64 + 2),
            2 => sym(NAMES[rng.below(NAMES.len() as u64) as usize]),
            _ => unit(ATOMS[rng.below(ATOMS.len() as u64) as usize]),
        };
    }
    let d = depth - 1;
    let many = |rng: &mut Lcg| (0..rng.below(3) + 2).map(|_| random_tree(rng, d)).collect::<Vec<Value>>();
    match rng.below(24) {
        0 | 1 => add(many(rng)),
        2 | 3 => mul(many(rng)),
        4 | 5 => pow(random_tree(rng, d), random_tree(rng, d)),
        6 => neg(random_tree(rng, d)),
        7..=9 => f1(UNARY[rng.below(UNARY.len() as u64) as usize], random_tree(rng, d)),
        10 => json!({ "type": "Atan2", "y": random_tree(rng, d), "x": random_tree(rng, d) }),
        11 => json!({ "type": "Apply", "name": NAMES[rng.below(NAMES.len() as u64) as usize], "args": many(rng) }),
        12 => json!({ "type": "Derivative", "body": random_tree(rng, d), "var": sym("x") }),
        13 => json!({ "type": "Integral", "body": random_tree(rng, d), "var": sym("t") }),
        14 => json!({ "type": "DefiniteIntegral", "body": random_tree(rng, d), "var": sym("x"), "lower": random_tree(rng, d), "upper": random_tree(rng, d) }),
        15 => json!({ "type": "Sum", "body": random_tree(rng, d), "var": sym("k"), "lower": int(0), "upper": random_tree(rng, d) }),
        16 => json!({ "type": "Limit", "body": random_tree(rng, d), "var": sym("x"), "point": random_tree(rng, d) }),
        17 => json!({ "type": "Series", "body": random_tree(rng, d), "var": sym("x"), "point": random_tree(rng, d), "order": int(4) }),
        18 => {
            let relation = ["Eq_", "Gt", "Ge", "Ne"][rng.below(4) as usize];
            json!({ "type": relation, "lhs": random_tree(rng, d), "rhs": random_tree(rng, d) })
        }
        19 => json!({ "type": "Piecewise", "pieces": [[random_tree(rng, d), random_tree(rng, d)], [random_tree(rng, d), unit("BoolTrue")]] }),
        20 => json!({ "type": "Interval", "start": random_tree(rng, d), "end": random_tree(rng, d), "flags": rng.below(4) }),
        21 => json!({ "type": "FiniteSet", "elements": many(rng) }),
        22 => json!({ "type": "Subs", "body": random_tree(rng, d), "var": sym("x"), "point": random_tree(rng, d) }),
        _ => json!({ "type": "LaplaceTransform", "body": random_tree(rng, d), "t": sym("t"), "s": sym("s") }),
    }
}

fn balanced(latex: &str) -> bool {
    let mut depth = 0i32;
    let mut escaped = false;
    for c in latex.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

#[test]
fn every_generated_tree_renders() {
    let mut rng = Lcg(0x5eed);
    for i in 0..5000 {
        let tree = random_tree(&mut rng, 5);
        let latex = tree_to_latex(&tree);
        assert!(!latex.is_empty(), "case {}: empty output for {}", i, tree);
        assert!(balanced(&latex), "case {}: unbalanced braces in {:?}", i, latex);
        if let Err(e) = ratex_parser::parse(&latex) {
            panic!("case {}: RaTeX couldn't parse {:?} (from {}): {:?}", i, latex, tree, e);
        }
    }
}
