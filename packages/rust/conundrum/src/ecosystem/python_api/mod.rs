//! What the `conundrum-py` package and Fluster say to each other. Typeshare makes the Swift and
//! Python types from these files, so change them here and then run `just python_types` in this repo
//! and `just write_python_api_types` in Fluster's.
//!
//! Every request is a POST of JSON to `/v1/<action>`; the actions are named on the request types.
//! Times are UTC milliseconds. In an update, a field that's left out keeps its value.

pub mod python_api_flashcards;
pub mod python_api_kanban;
pub mod python_api_library;
