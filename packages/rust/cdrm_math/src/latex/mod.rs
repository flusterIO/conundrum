//! # LaTeX output
//!
//! Expressions are printed from symplex's serializable expression tree
//! ([`symplex::tree::ExprTree`]), as JSON. Working from the serialized form keeps the printer
//! independent of symplex's internal node layout: it reads each node's `type` and fields by name,
//! and prints anything it doesn't recognise as `\operatorname{Type}(children)` instead of failing.
//!
//! The output is plain LaTeX math (no `$` delimiters) using only commands KaTeX and RaTeX support,
//! so Conundrum renders it the same way in every target.

mod printer;
mod symbols;

pub use printer::tree_to_latex;
pub use symbols::{function_name_latex, symbol_latex};
