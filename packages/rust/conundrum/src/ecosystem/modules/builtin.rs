//! The modules Conundrum comes with. Each is made the first time a note imports it.

pub mod linear_algebra;
pub mod physics;
pub mod reference;
pub mod stats;
#[cfg(not(target_arch = "wasm32"))]
pub mod table;

use std::sync::LazyLock;

use rhai::{Module, Shared};

/// The names notes can import.
pub fn builtin_names() -> &'static [&'static str] {
    const EVERYWHERE: &[&str] = &["classical_physics", "linear_algebra", "relativistic_physics", "stats"];
    const IN_APPS: &[&str] = &["classical_physics", "linear_algebra", "relativistic_physics", "stats", "table"];
    if cfg!(target_arch = "wasm32") { EVERYWHERE } else { IN_APPS }
}

/// The built-in module with this name.
pub fn builtin(name: &str) -> Option<Shared<Module>> {
    #[cfg(test)]
    if name == "test_builtin" {
        let mut module = Module::new();
        module.set_id("test_builtin");
        module.set_native_fn("answer", || Ok(42 as rhai::INT));
        module.build_index();
        return Some(module.into());
    }
    static LINEAR_ALGEBRA: LazyLock<Shared<Module>> = LazyLock::new(linear_algebra::module);
    static CLASSICAL: LazyLock<Shared<Module>> = LazyLock::new(physics::classical::module);
    static RELATIVISTIC: LazyLock<Shared<Module>> = LazyLock::new(physics::relativistic::module);
    static STATS: LazyLock<Shared<Module>> = LazyLock::new(stats::module);
    #[cfg(not(target_arch = "wasm32"))]
    static TABLE: LazyLock<Shared<Module>> = LazyLock::new(table::module);
    match name {
        "linear_algebra" => Some(LINEAR_ALGEBRA.clone()),
        "classical_physics" => Some(CLASSICAL.clone()),
        "relativistic_physics" => Some(RELATIVISTIC.clone()),
        "stats" => Some(STATS.clone()),
        #[cfg(not(target_arch = "wasm32"))]
        "table" => Some(TABLE.clone()),
        _ => None,
    }
}

/// How the values of these modules look as text, which Rhai would show by their type's name.
pub(crate) fn shown(value: &rhai::Dynamic) -> Option<String> {
    if let Some(matrix) = value.read_lock::<linear_algebra::Matrix>() {
        return Some(matrix.to_string());
    }
    if let Some(line) = value.read_lock::<stats::Regression>() {
        return Some(line.to_string());
    }
    value.read_lock::<stats::distribution::Distribution>().map(|d| d.to_string())
}

/// The LaTeX of these modules' mathematical values, the same as their `latex()` gives.
pub(crate) fn latex(value: &rhai::Dynamic) -> Option<String> {
    if let Some(matrix) = value.read_lock::<linear_algebra::Matrix>() {
        return Some(matrix.latex());
    }
    if let Some(line) = value.read_lock::<stats::Regression>() {
        return Some(line.latex());
    }
    value.read_lock::<stats::distribution::Distribution>().map(|d| d.latex())
}
