//! The Rhai runtime behind the `Logic` and `Plot` components
//! (`lang/lib/ui/components/computation`): the per-document runtime they share, value formatting
//! and plot drawing. See `docs/ai_notes/rhai_logic_and_plots.md`.
pub mod logic_runtime;
pub mod plot_svg;
pub mod rhai_value_format;
