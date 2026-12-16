//! Tabular data that notes can plot by name: `<ScatterPlot data="experiment_1" x="time" y="voltage" />`.
//!
//! The compiler can't read files on its own (notes compile inside the iPad and Mac apps' sandboxes
//! and in the browser). The CLI registers the CSV files next to a note before compiling; the apps
//! give their library's datasets on demand through a [`dataset_provider::DatasetProvider`].
pub mod dataset;
#[cfg(not(target_arch = "wasm32"))]
pub mod dataset_provider;
pub mod dataset_registry;
#[cfg(not(target_arch = "wasm32"))]
pub mod dataset_view;
