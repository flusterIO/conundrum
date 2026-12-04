//! `cdrm tui`: an editor and a live terminal preview, side by side, for a directory of notes.
//!
//! The editor is a real terminal editor (Helix by default, `$CDRM_EDITOR` to change it) running
//! in a pseudo-terminal; its screen is drawn into the left pane. The preview compiles the open
//! file to Conundrum's `Terminal` target and re-renders whenever the file is saved.
//!
//! Built only with the `tui` feature.
mod app;
mod editor;
mod finder;
mod keys;
mod preview;
mod term_view;

pub use app::run;
