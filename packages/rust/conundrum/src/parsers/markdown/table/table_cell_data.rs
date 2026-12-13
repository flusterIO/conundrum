use std::sync::Arc;

use crate::{
    lang::{
        lib::ui::ui_types::children::Children,
        runtime::{
            state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ArcState,
        },
    },
    parsers::conundrum::logic::number::conundrum_number::ConundrumNumber,
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
#[serde(tag = "tag", content = "content")]
pub enum TableCellData {
    /// Headings are made unique to allow for customizablity when the
    /// programming layer finally makes it onboard, but they're really the same
    /// as the body cells apart from the ablity to accept numeric content.
    Heading(Children),
    Conundrum(Children),
    Numeric(ConundrumNumber),
}

impl TableCellData {
    pub fn render(&self, state: ArcState) -> ConundrumModalResult<String> {
        match self {
            TableCellData::Numeric(n) => Ok(n.to_string()),
            TableCellData::Conundrum(c) => c.render(Arc::clone(&state)),
            TableCellData::Heading(h) => h.render(Arc::clone(&state)),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn to_polars_value(
        &self,
        state: ArcState,
    ) -> ConundrumModalResult<polars::prelude::AnyValue> {
        match self {
            Self::Heading(h) => {
                let _state = Arc::clone(&state);
                let s = h.render(_state)?;
                Ok(polars::prelude::AnyValue::StringOwned(s.into()))
            }
            Self::Conundrum(c) => {
                let _state = Arc::clone(&state);
                let s = c.render(_state)?;
                Ok(polars::prelude::AnyValue::StringOwned(s.into()))
            }
            Self::Numeric(n) => match n {
                ConundrumNumber::Float(f) => Ok(polars::prelude::AnyValue::Float64(f.0)),
                ConundrumNumber::Int(n) => Ok(polars::prelude::AnyValue::Int64(n.0)),
            },
        }
    }
}
