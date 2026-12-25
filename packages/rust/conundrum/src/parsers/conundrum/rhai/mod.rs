//! The Rhai runtime behind the `Logic` component (`lang/lib/ui/components/computation`) and the
//! plot components (`lang/lib/ui/components/academic/plotting`): the per-document runtime they
//! share and value formatting. See `docs/ai_notes/rhai_logic_and_plots.md` and
//! `docs/ai_notes/plotting.md`.
mod array_functions;
mod array_math;
#[cfg(test)]
mod array_tests;
pub mod logic_cell;
pub mod logic_runtime;
pub mod logic_state;
pub mod physical_constants;
#[rustfmt::skip]
pub mod physical_constants_generated;
pub(crate) mod rhai_latex;
pub mod rhai_value_format;
#[cfg(test)]
mod module_import_tests;
