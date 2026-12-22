//! Rhai modules that notes import: `import "table" as table;`, `import "fluster/lab" as lab;`.
//!
//! A name without a `/` is built in. Otherwise the part before the `/` names a provider, which the
//! host sets ([`module_provider::set_module_provider`]), and the rest is the module's name there.
//!
//! - [`import_scanner`] finds a script's imports without running it.
//! - [`module_registry`] keeps sources and loaded modules between compiles.
//! - [`module_session`] is one note's view: the same version of a module for a whole compile.
pub mod builtin;
pub mod import_scanner;
pub mod module_name;
pub mod module_provider;
pub mod module_registry;
pub mod module_session;
