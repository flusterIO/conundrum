use std::sync::Arc;

use polars::io::{SerWriter, csv::write::CsvWriter};

use crate::lang::runtime::{
    state::{
        conundrum_error::ConundrumError,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
    },
    traits::conundrum_input::ArcState,
};

pub struct CDRMDataFrame(pub polars::frame::DataFrame);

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
