//! The physics modules: `classical_physics` and `relativistic_physics`. Both work in the browser
//! build too.
//!
//! Each formula is written once, on [`Quantity`](quantity::Quantity), and works on numbers, lists of
//! them, table columns and symbols.

pub mod classical;
mod quantity;
pub mod relativistic;

/// Registers a formula: `formula!(m, |k| weight(mass: NotNegative) = mass * k.g());`.
///
/// Each input has the [`Limit`](quantity::Limit) its values must meet, and is a `Quantity` in the
/// formula. `k` has the constants, as numbers or, when an input is a symbol, as letters. The formula
/// gives a `Quantity`, or an array of names and quantities, which becomes a map.
macro_rules! formula {
    ($m:ident, |$k:tt| $name:ident($($input:ident: $limit:ident),+) = $body:expr) => {
        $m.set_native_fn(stringify!($name), move |$($input: rhai::Dynamic),+| {
            $(let $input = quantity::Quantity::read(stringify!($input), &$input, quantity::Limit::$limit)?;)+
            let $k = quantity::Constants::beside(&[$(&$input),+]);
            quantity::Answer::from($body).finish(stringify!($name))
        });
    };
}
use formula;

#[cfg(test)]
mod tests {
    use rhai::{Array, Dynamic};

    use super::{classical, relativistic};
    use crate::parsers::conundrum::rhai::logic_runtime::build_engine;

    fn run(code: &str) -> Result<Dynamic, String> {
        let mut engine = build_engine(None);
        engine.register_static_module("p", classical::module());
        engine.register_static_module("rel", relativistic::module());
        engine.eval::<Dynamic>(code).map_err(|e| e.to_string())
    }

    fn near(code: &str, found: f64, expected: f64, allowed: f64) {
        assert!((found - expected).abs() <= allowed * expected.abs(), "{code}: {found}, not {expected}");
    }

    pub(super) fn close(code: &str, expected: f64, allowed: f64) {
        near(code, run(code).unwrap_or_else(|e| panic!("{code}: {e}")).as_float().unwrap(), expected, allowed);
    }

    pub(super) fn close_list(code: &str, expected: &[f64]) {
        let list = run(code).unwrap().cast::<Array>();
        assert_eq!(list.len(), expected.len(), "{code}");
        for (found, expected) in list.iter().zip(expected) {
            near(code, found.as_float().unwrap(), *expected, 1e-9);
        }
    }

    pub(super) fn latex_contains(code: &str, parts: &[&str]) {
        let latex = run(&format!("{code}.latex()")).unwrap().to_string();
        assert!(parts.iter().all(|part| latex.contains(part)), "{code}: {latex}");
    }

    /// The formula of symbols, with these values put in, gives what it gives for the numbers.
    pub(super) fn same_with_symbols(function: &str, values: &[(&str, f64)]) {
        let join = |f: &dyn Fn(&(&str, f64)) -> String| values.iter().map(f).collect::<Vec<_>>().join(", ");
        let expected = run(&format!("{function}({})", join(&|(_, v)| format!("{v:?}")))).unwrap().as_float().unwrap();
        let symbols = join(&|(name, _)| format!("sym(\"{name}\")"));
        let given = join(&|(name, v)| format!("{name}: {v:?}"));
        let code = format!("{function}({symbols}).value(#{{ {given}, c: Const::c, G: Const::G, g: Const::g }})");
        close(&code, expected, 1e-7);
    }

    pub(super) fn refuses(code: &str, words: &str) {
        let error = run(code).expect_err(code);
        assert!(error.contains(words), "{code}: {error}");
    }

    #[test]
    fn symbols_can_be_differentiated() {
        let slope = run("p::kinetic_energy(3, sym(\"v\")).diff(\"v\").value(#{ v: 2 })").unwrap().as_float().unwrap();
        near("the slope of kinetic energy", slope, 6.0, 1e-9);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn works_on_table_columns_with_gaps() {
        let mut engine = build_engine(None);
        engine.register_static_module("p", classical::module());
        engine.register_static_module("table", super::super::table::module());
        let list = engine.eval::<Array>("let t = table::from_csv(\"n,v\\n1,1\\n2,\\n3,3\"); p::kinetic_energy(2, t[\"v\"])").unwrap();
        assert_eq!(list[0].as_float().unwrap(), 1.0);
        assert!(list[1].is_unit());
        assert_eq!(list[2].as_float().unwrap(), 9.0);
    }
}
