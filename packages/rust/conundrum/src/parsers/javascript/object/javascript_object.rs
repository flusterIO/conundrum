use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use winnow::{
    Parser,
    combinator::{delimited, separated},
};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        runtime::{
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                fluster_component_result::ConundrumComponentResult,
                jsx_component_result::JsxComponentResult,
                mdx_component_result::MdxComponentResult,
            },
        },
    },
    parsers::{
        conundrum::logic::string::conundrum_string::ConundrumString,
        javascript::{
            javascript_parser_trait::JavascriptParser, object::javascript_key_value_pair::JavascriptObjectKeyValuePair,
        },
        parser_components::white_space_delimited::white_space_delimited,
    },
};

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JavascriptObjectResult {
    pub data: DashMap<String, ParsedElement>,
}

impl JavascriptObjectResult {
    pub fn from_kv_pair_vec(entries: Vec<JavascriptObjectKeyValuePair>) -> Self {
        let data = DashMap::new();
        for entry in entries {
            data.insert(entry.key, *entry.value);
        }
        JavascriptObjectResult { data }
    }
}

impl JavascriptParser<JavascriptObjectResult> for JavascriptObjectResult {
    fn parse_javascript(input: &mut ConundrumInput) -> ConundrumModalResult<JavascriptObjectResult> {
        let entries: Vec<JavascriptObjectKeyValuePair> =
            delimited('{',
                      separated(0.., white_space_delimited(JavascriptObjectKeyValuePair::parse_javascript), ','),
                      '}').parse_next(input)?;

        let data: DashMap<String, ParsedElement> = DashMap::new();

        for entry in entries {
            data.insert(entry.key, *entry.value);
        }

        Ok(JavascriptObjectResult { data })
    }
}

impl JsxComponentResult for JavascriptObjectResult {
    fn to_jsx_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut s = String::from("{\n");
        for (k, v) in self.data.clone() {
            if let Ok(key) = ConundrumString::new(k.as_str()).to_quoted_string() {
                let val_string = v.to_mdx_component(Arc::clone(&res))?;
                s += format!("\"{}\": {}", key, val_string).as_str();
            }
        }
        s += "\n};";
        Ok(s.to_string())
    }
}

impl ConundrumComponentResult for JavascriptObjectResult {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        if state.is_markdown_or_plain_text() {
            drop(state);
            Ok(String::from(""))
        } else {
            drop(state);
            self.to_jsx_component(res)
        }
    }
}
