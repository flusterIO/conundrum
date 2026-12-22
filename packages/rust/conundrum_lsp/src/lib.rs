//! The Conundrum language server (`conundrum-lsp`). Native only: it needs tokio's stdio and the
//! tree-sitter grammar.

#[cfg(not(target_arch = "wasm32"))]
pub mod server;
#[cfg(not(target_arch = "wasm32"))]
pub mod rhai_completion;
#[cfg(not(target_arch = "wasm32"))]
pub mod rhai_diagnostics;
#[cfg(not(target_arch = "wasm32"))]
pub mod rhai_modules;
#[cfg(not(target_arch = "wasm32"))]
pub mod snippets;
