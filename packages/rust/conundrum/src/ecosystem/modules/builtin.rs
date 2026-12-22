//! The modules Conundrum comes with. Each is made the first time a note imports it.

use rhai::{Module, Shared};

/// The names notes can import.
pub fn builtin_names() -> &'static [&'static str] {
    &[]
}

pub(crate) fn builtin(name: &str) -> Option<Shared<Module>> {
    #[cfg(test)]
    if name == "test_builtin" {
        let mut module = Module::new();
        module.set_id("test_builtin");
        module.set_native_fn("answer", || Ok(42 as rhai::INT));
        module.build_index();
        return Some(module.into());
    }
    let _ = name;
    None
}
