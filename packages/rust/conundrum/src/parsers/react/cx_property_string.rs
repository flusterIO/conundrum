use std::sync::Arc;
use winnow::{
    Parser,
    combinator::{delimited, repeat},
};

use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::conundrum_input::{ArcState, ConundrumInput},
    },
    parsers::{
        conundrum::logic::object::object::ConundrumObject,
        javascript::object::javascript_key_value_pair::JavascriptObjectKeyValuePair,
        parser_components::white_space_delimited::white_space_delimited,
        parsers_shared::space_or_new_line::space_or_newline0,
        react::parser_components::jsx_properties::any_jsx_property::any_jsx_property,
    },
};

pub struct CXPropertyString(pub String);

impl CXPropertyString {
    pub fn to_object(&self, res: ArcState) -> ConundrumModalResult<ConundrumObject> {
        let mut input = ConundrumInput {
            input: self.0.as_str(),
            state: Arc::clone(&res),
        };

        let props_kv: Vec<JavascriptObjectKeyValuePair> =
            repeat(0.., white_space_delimited(any_jsx_property)).parse_next(&mut input)?;

        let props = ConundrumObject::from_kv_pair_vec(props_kv);
        Ok(props)
    }
}
