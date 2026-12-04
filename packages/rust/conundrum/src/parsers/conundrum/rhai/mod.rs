//! The Rhai runtime behind the `Logic` component (`lang/lib/ui/components/computation`) and the
//! plot components (`lang/lib/ui/components/academic/plotting`): the per-document runtime they
//! share and value formatting. See `docs/ai_notes/rhai_logic_and_plots.md` and
//! `docs/ai_notes/plotting.md`.
pub mod logic_runtime;
pub mod rhai_value_format;
