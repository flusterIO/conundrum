//! Array literals in component properties: `x={[0, 1, 2]}`, `labels={["a", "b"]}`, and nested
//! arrays for grids, `z={[[1, 2], [3, 4]]}`.

use serde::{Deserialize, Serialize};
use winnow::{
    Parser,
    combinator::{delimited, opt, separated},
};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        runtime::{
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                fluster_component_result::ConundrumComponentResult,
            },
        },
    },
    parsers::{
        conundrum::logic::{object::object::ConundrumObject, token::ConundrumLogicToken},
        javascript::object::javascript_object_value::javascript_object_value,
        parser_components::consume_white_space::consume_white_space,
    },
};

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConundrumArray(pub Vec<ConundrumLogicToken>);

impl ConundrumArray {
    /// Every item as a number, or `None` if any item isn't one.
    pub fn as_numbers(&self) -> Option<Vec<f64>> {
        self.0
            .iter()
            .map(|item| match item {
                ConundrumLogicToken::Number(n) => Some(n.as_float()),
                _ => None,
            })
            .collect()
    }

    /// Every item as a string, or `None` if any item isn't one.
    pub fn as_strings(&self) -> Option<Vec<String>> {
        self.0
            .iter()
            .map(|item| match item {
                ConundrumLogicToken::String(s) => Some(s.0.clone()),
                _ => None,
            })
            .collect()
    }

    /// Rows of numbers (`[[1, 2], [3, 4]]`), or `None` if this isn't an array of number arrays.
    pub fn as_number_rows(&self) -> Option<Vec<Vec<f64>>> {
        self.0
            .iter()
            .map(|item| match item {
                ConundrumLogicToken::Array(row) => row.as_numbers(),
                _ => None,
            })
            .collect()
    }

    /// The array as written, for text output.
    pub fn source(&self) -> String {
        let items: Vec<String> = self.0
                                     .iter()
                                     .map(|item| match item {
                                         ConundrumLogicToken::Number(n) => n.as_float().to_string(),
                                         ConundrumLogicToken::String(s) => format!("{:?}", s.0),
                                         ConundrumLogicToken::Bool(b) => b.0.to_string(),
                                         ConundrumLogicToken::Array(a) => a.source(),
                                         ConundrumLogicToken::Lambda(l) => l.source(),
                                         _ => String::from("…"),
                                     })
                                     .collect();
        format!("[{}]", items.join(", "))
    }
}

/// Parses `[item, item, …]`, where each item is any property value (numbers, strings, nested
/// arrays, …). A trailing comma is allowed.
pub fn conundrum_array(input: &mut ConundrumInput) -> ConundrumModalResult<ConundrumArray> {
    let items: Vec<ConundrumLogicToken> =
        delimited(('[', consume_white_space(0..)),
                  separated(0.., javascript_object_value, (consume_white_space(0..), ',', consume_white_space(0..))),
                  (consume_white_space(0..), opt((',', consume_white_space(0..))), ']')).parse_next(input)?;
    Ok(ConundrumArray(items))
}

impl ConundrumComponentResult for ConundrumArray {
    fn to_conundrum_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("{{{}}}", self.source()))
    }
}

impl ConundrumObject {
    /// The array at `key`, if the property is one.
    pub fn get_array(&self, key: &str) -> Option<ConundrumArray> {
        let entry = self.data.get(key)?;
        match entry.value() {
            ParsedElement::Logic(ConundrumLogicToken::Array(a)) => Some(a.clone()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    #[test]
    fn parses_numbers_strings_and_nested_arrays() {
        let mut input = wrap_test_conundrum_content("[1, -2.5, 3,]");
        assert_eq!(conundrum_array(&mut input).unwrap().as_numbers(), Some(vec![1.0, -2.5, 3.0]));

        let mut input = wrap_test_conundrum_content("[\"a\", \"b\"]");
        assert_eq!(conundrum_array(&mut input).unwrap().as_strings(), Some(vec!["a".to_string(), "b".to_string()]));

        let mut input = wrap_test_conundrum_content("[[1, 2], [3, 4]]");
        assert_eq!(conundrum_array(&mut input).unwrap().as_number_rows(),
                   Some(vec![vec![1.0, 2.0], vec![3.0, 4.0]]));
    }

    #[test]
    fn parses_an_empty_array() {
        let mut input = wrap_test_conundrum_content("[ ]");
        assert!(conundrum_array(&mut input).unwrap().0.is_empty());
    }
}
