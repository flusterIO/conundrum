//! Helpers for the text compile targets: Markdown and the terminal (ANSI).
pub mod ansi;
pub mod markdown_format;
pub mod terminal;
pub mod terminal_graphics;
pub mod terminal_plot;
#[cfg(feature = "terminal_graphics")]
pub mod terminal_plot_image;
pub mod terminal_table;
