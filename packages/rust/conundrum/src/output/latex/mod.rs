//! The LaTeX compile target, and the project made from it: a `main.tex` people can edit, take to
//! Overleaf or move into a journal's template.
//!
//! [`latex_target`] writes each element as the LaTeX someone would type themselves. What it can't
//! settle alone (pictures, citations, footnotes, code) it leaves as a [`marker`], which [`project`]
//! replaces. Charts are drawn by Typst, as in the PDF.
//!
//! Only `latex_target` and `export` know the rest of the crate.
pub mod bib;
pub mod escape;
#[cfg(all(feature = "pdf", not(target_arch = "wasm32")))]
pub mod export;
pub mod latex_target;
#[cfg(all(test, feature = "pdf"))]
mod latex_tests;
pub mod marker;
pub mod math;
pub mod project;
pub mod symbols;
