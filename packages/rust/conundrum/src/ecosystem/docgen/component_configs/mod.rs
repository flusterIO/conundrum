//! # Component configs
//!
//! The Rust home of the embeddable component configs that used to live only in
//! `webview_utils/src/features/mdx/embeddable_mdx_components/component_configs.ts`:
//! names, categories, descriptions, snippets and the other per-component data
//! that documentation is generated from.
//!
//! The Zod schemas, CodeMirror completion objects and faker test-content
//! generators stay in TypeScript, since they only exist at TypeScript runtime.

pub mod component_category;
pub mod component_snippet;
pub mod configs;
pub mod embeddable_component_config;
