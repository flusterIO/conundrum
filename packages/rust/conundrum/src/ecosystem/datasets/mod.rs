//! Tabular data that notes can plot by name: `<ScatterPlot data="experiment_1" x="time" y="voltage" />`.
//!
//! The compiler can't read files on its own (notes compile inside the iPad and Mac apps' sandboxes
//! and in the browser), so the host registers datasets by name before compiling: the apps from
//! their stored data, the CLI from the CSV files next to a note.
pub mod dataset;
pub mod dataset_registry;
