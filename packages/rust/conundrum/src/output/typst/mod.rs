//! The Typst compile target, and the PDFs made from it.
//!
//! [`typst_target`] writes each element as a call to a function in `embedded/typst/conundrum.typ`,
//! which decides how it looks on paper. [`render_pdf`] typesets the result. See
//! `docs/superpowers/specs/2026-12-22-typst-pdf-export-design.md` in the Fluster repository.
pub mod chart;
pub mod escape;
#[cfg(all(feature = "pdf", not(target_arch = "wasm32")))]
pub mod render_pdf;
pub mod typst_target;
#[cfg(all(test, feature = "pdf"))]
mod typst_tests;
