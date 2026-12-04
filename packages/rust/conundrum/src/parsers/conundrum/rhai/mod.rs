//! Rhai-powered computation in notes: `<Logic>` cells, plots driven by arrow functions, and the
//! per-document runtime they share. See `docs/ai_notes/rhai_logic_and_plots.md`.
pub mod computed_element;
pub mod logic_block;
pub mod logic_runtime;
pub mod plot;
pub mod plot_svg;
pub mod rhai_value_format;
