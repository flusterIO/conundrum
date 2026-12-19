use conundrum_lang::ecosystem::db::parameters::general::pagination::PaginationParams;
use conundrum_lang::lang::runtime::queries::icons::search_icons_to_docs_html;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;

/// The HTML of the icons matching the query, for the `Icon??` documentation.
#[wasm_bindgen]
pub fn search_conundrum_icons_to_docs_html(query: String, page: usize, per_page: usize) -> Result<String, JsValue> {
    search_icons_to_docs_html(&query,
                              PaginationParams { per_page: per_page as u32,
                                                 page: page as u32 })
        .map_err(|e| serde_wasm_bindgen::to_value(&e).unwrap_or_default())
}
