#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use polars::io::{SerWriter, csv::write::CsvWriter};

#[cfg(not(target_arch = "wasm32"))]
use crate::lang::runtime::{
    state::{
        conundrum_error::ConundrumError,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
    },
    traits::conundrum_input::ArcState,
};

#[cfg(not(target_arch = "wasm32"))]
pub struct CDRMDataFrame(pub polars::frame::DataFrame);

// The browser table renderer currently uses an empty CSV payload, so it does not
// need to construct or serialize a Polars dataframe.
#[cfg(target_arch = "wasm32")]
pub struct CDRMDataFrame;

#[cfg(not(target_arch = "wasm32"))]
impl CDRMDataFrame {
    pub fn to_csv_string(&mut self, state: ArcState) -> ConundrumModalResult<String> {
        let mut buf = Vec::new();
        CsvWriter::new(&mut buf).finish(&mut self.0).map_err(|e| {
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
            winnow::error::ErrMode::Cut(ConundrumErrorVariant::TableError(format!("{:?}", e)))
        })?;
        let csv_string = String::from_utf8(buf).map_err(|e| {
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
            winnow::error::ErrMode::Cut(ConundrumErrorVariant::TableError(format!("{:?}", e)))
        })?;
        Ok(csv_string)
    }
}

#[cfg(target_arch = "wasm32")]
impl CDRMDataFrame {
    pub fn empty() -> Self {
        Self
    }
}
