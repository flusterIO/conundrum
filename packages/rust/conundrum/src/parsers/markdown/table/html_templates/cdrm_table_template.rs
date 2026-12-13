use std::sync::Arc;

use askama::Template;

use crate::{
    ecosystem::dataframe::cdrm_dataframe::CDRMDataFrame,
    lang::{
        lib::{std_lib_impls::json_string::QuotedString, ui::ui_types::children::Children},
        runtime::{
            state::{
                conundrum_error::ConundrumError, conundrum_error_variant::ConundrumErrorVariant,
            },
            traits::conundrum_input::ArcState,
        },
    },
};

/// ## Template (HTML)
///
/// ```askama
/// <cdrm-table csv={{csv_string}} {% if !self.has_header -%}no-header{%- endif %} {% if self.no_filter -%}no-filter{%- endif %} {% if let Some(_caption) = self.caption -%}caption={{_caption}}{%- endif %}></cdrm-table>
/// ```
#[derive(Template)]
#[template(ext = "html", in_doc = true, escape = "none")]
pub struct CDRMTableTemplate {
    pub csv_string: String,
    pub has_header: bool,
    caption: Option<String>,
    pub no_filter: bool,
}

impl CDRMTableTemplate {
    #[cfg(target_arch = "wasm32")]
    fn get_csv_string(df: CDRMDataFrame, state: ArcState) -> String {
        let _ = (df, state);
        String::from("\"\"")
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn get_csv_string(mut df: CDRMDataFrame, state: ArcState) -> String {
        let s = std::sync::Arc::clone(&state);
        df.to_csv_string(s)
            .and_then(|s| {
                s.to_quoted_string().map_err(|e| {
                    let s = Arc::clone(&state);
                    let mut sa = s.write_arc();
                    sa.push_warning(ConundrumError::from_msg_and_details(
                        "Table Error",
                        format!(
                            "Conundrum failed to parse a table with the following error: {:?}",
                            e
                        )
                        .as_str(),
                    ));
                    drop(sa);
                    winnow::error::ErrMode::Cut(ConundrumErrorVariant::TableError(format!(
                        "{:?}",
                        e
                    )))
                })
            })
            .unwrap_or(String::from("\"\""))
    }
    fn render_caption(caption: Option<Children>, state: ArcState) -> Option<String> {
        caption.as_ref().cloned().and_then(|c| {
            let _state = Arc::clone(&state);
            c.render(_state)
                .map_err(|e| {
                    let nested_state  = Arc::clone(&state);
                    nested_state.write_arc().push_warning(ConundrumError::from_msg_and_details("Table Caption Error", format!("Conundrum failed attempting to render the caption for a table with the following error: {:?}", e).as_str()));
                })
                .ok()
        })
    }
    pub fn from_dataframe(
        df: CDRMDataFrame,
        state: ArcState,
        has_header: bool,
        caption: Option<Children>,
        no_filter: bool,
    ) -> Self {
        let _state = Arc::clone(&state);
        let csv_string = CDRMTableTemplate::get_csv_string(df, _state.clone());
        drop(_state);
        let nested_state = Arc::clone(&state);
        CDRMTableTemplate {
            csv_string,
            has_header,
            caption: Self::render_caption(caption, nested_state)
                .and_then(|s| s.to_quoted_string().ok()),
            no_filter,
        }
    }
}
