pub mod table_component;
pub mod table_html_templ;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod calculated_table_tests;
