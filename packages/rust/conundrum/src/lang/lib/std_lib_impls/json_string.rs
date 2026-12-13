use crate::lang::runtime::state::{
    conundrum_error::ConundrumError,
    conundrum_error_variant::{ConundrumErrorVariant, ConundrumResult},
};

pub trait QuotedString {
    fn to_quoted_string(&self) -> ConundrumResult<String>;
    fn to_quoted_string_with_fallback(&self) -> String;
}

impl QuotedString for String {
    fn to_quoted_string(&self) -> ConundrumResult<String> {
        let s = serde_json::to_string(&self).map_err(|e| {
            log::error!("Serialization Error: {:#?}", e);
            ConundrumErrorVariant::SerializationError {
                entity_name: "String".to_string(),
            }
        })?;
        Ok(s)
    }

    fn to_quoted_string_with_fallback(&self) -> String {
        self.to_quoted_string()
            .unwrap_or(format!("\"{}\"", self.clone()))
    }
}
