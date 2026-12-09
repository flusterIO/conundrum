//! Physical constants in Rhai: `Const::c`, `Const::mu_0`, `Const::G`, `Const::M_earth`, … plus
//! `Const::unit("c")`, `Const::uncertainty("G")` and `Const::describe("M_sun")`.
//!
//! The table (`physical_constants_generated.rs`) is generated from scipy's and astropy's constants
//! by `scripts/constants/generate_physical_constants.py` (`just generate-constants`): every current
//! CODATA entry, scipy's short names and unit conversions, and astropy's astronomical constants.
//! Values are SI `f64`s, which hold all of them (up to ~1e30) at full CODATA precision.

use std::sync::LazyLock;

use rhai::{Engine, FLOAT, ImmutableString, Module, Shared};

pub use super::physical_constants_generated::{PHYSICAL_CONSTANTS, PhysicalConstant};

/// The Rhai module name: constants are `Const::<name>`.
pub const MODULE_NAME: &str = "Const";

/// The constant named `name` (its Rhai name, e.g. `mu_0`).
pub fn find(name: &str) -> Option<&'static PhysicalConstant> {
    PHYSICAL_CONSTANTS.iter().find(|c| c.name == name)
}

static MODULE: LazyLock<Shared<Module>> = LazyLock::new(|| {
    let mut module = Module::new();
    for constant in PHYSICAL_CONSTANTS {
        module.set_var(constant.name, constant.value as FLOAT);
    }
    let _ = module.set_native_fn("unit", |name: ImmutableString| {
                      Ok(find(&name).map(|c| c.unit).unwrap_or_default().to_string())
                  });
    let _ = module.set_native_fn("uncertainty", |name: ImmutableString| {
                      Ok(find(&name).map(|c| c.uncertainty as FLOAT).unwrap_or(0.0))
                  });
    let _ = module.set_native_fn("describe", |name: ImmutableString| {
                      Ok(match find(&name) {
                          Some(c) => describe(c),
                          None => format!("There's no constant named `{}`.", name),
                      })
                  });
    module.build_index();
    Shared::new(module)
});

/// `value unit (± uncertainty): description [source]`.
pub fn describe(constant: &PhysicalConstant) -> String {
    let mut text = format!("{}", constant.value);
    if !constant.unit.is_empty() {
        text += &format!(" {}", constant.unit);
    }
    if constant.uncertainty != 0.0 {
        text += &format!(" (± {})", constant.uncertainty);
    }
    format!("{}: {} [{}]", text, constant.description, constant.source)
}

/// Makes `Const::…` available to Rhai code run by `engine`.
pub fn register(engine: &mut Engine) {
    engine.register_static_module(MODULE_NAME, MODULE.clone());
}

#[cfg(test)]
mod tests {
    use rhai::Engine;

    use super::*;

    fn eval(code: &str) -> FLOAT {
        let mut engine = Engine::new();
        register(&mut engine);
        engine.eval::<FLOAT>(code).unwrap_or_else(|e| panic!("{code}: {e}"))
    }

    #[test]
    fn constants_are_available_as_const_name() {
        assert_eq!(eval("Const::c"), 299_792_458.0);
        assert_eq!(eval("Const::speed_of_light_in_vacuum"), 299_792_458.0);
        assert!((eval("Const::mu_0") - 1.256_637_061e-6).abs() < 1e-14);
        assert!((eval("Const::M_earth") / 5.972e24 - 1.0).abs() < 1e-3);
        assert!((eval("Const::M_sun * Const::G") / eval("Const::GM_sun") - 1.0).abs() < 1e-9);
        assert_eq!(eval("2.0 * Const::inch"), 0.0508);
    }

    #[test]
    fn metadata_functions() {
        let mut engine = Engine::new();
        register(&mut engine);
        assert_eq!(engine.eval::<String>(r#"Const::unit("c")"#).unwrap(), "m s^-1");
        assert!(engine.eval::<FLOAT>(r#"Const::uncertainty("G")"#).unwrap() > 0.0);
        assert!(engine.eval::<String>(r#"Const::describe("M_sun")"#).unwrap().contains("kg"));
    }

    #[test]
    fn the_table_is_well_formed() {
        let mut names = std::collections::HashSet::new();
        for c in PHYSICAL_CONSTANTS {
            assert!(names.insert(c.name), "duplicate constant {}", c.name);
            assert!(c.value.is_finite() && c.uncertainty.is_finite(), "{}", c.name);
            assert!(c.name.chars().next().is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_'), "{}", c.name);
            assert!(c.name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_'), "{}", c.name);
        }
        assert!(PHYSICAL_CONSTANTS.len() > 400);
    }
}
