//! Rhai values as the JSON a template is filled in with.

use std::collections::BTreeMap;

use rhai::Dynamic;
use serde_json::{Map, Number, Value};

use crate::{
    ecosystem::arrays::nd_array::{NdArray, extent},
    lang::elements::parsed_elements::ParsedElement,
    parsers::conundrum::{
        logic::{
            number::{conundrum_float::ConundrumFloat, conundrum_int::ConundrumInt, conundrum_number::ConundrumNumber},
            object::object::ConundrumObject,
            token::ConundrumLogicToken,
        },
        rhai::rhai_value_format::format_dynamic,
    },
};

/// Templates are filled in with JavaScript, which rounds whole numbers past this one.
const LARGEST_EXACT_INTEGER: u64 = 1 << 53;

/// The JSON of a Rhai map, or `None` when `value` isn't one. A table in it is a list of its rows,
/// and anything else JSON has no form for, like a symbolic expression, is the text a block shows.
pub fn map_to_json(value: &Dynamic) -> Option<Value> {
    value.is_map().then(|| from_dynamic(value))
}

/// The JSON of a property that's already been read.
pub fn object_to_json(object: &ConundrumObject) -> Value {
    // Sorted, as in a Rhai map: `{{#each}}` goes through the names in the order they're in.
    let items: BTreeMap<String, Value> =
        object.data
              .iter()
              .map(|entry| {
                  let value = match entry.value() {
                      ParsedElement::Logic(token) => from_token(token),
                      _ => Value::Null,
                  };
                  (entry.key().clone(), value)
              })
              .collect();
    Value::Object(items.into_iter().collect())
}

fn from_token(token: &ConundrumLogicToken) -> Value {
    match token {
        ConundrumLogicToken::Number(ConundrumNumber::Int(ConundrumInt(i))) => integer(*i),
        ConundrumLogicToken::Number(ConundrumNumber::Float(ConundrumFloat(f))) => float(*f),
        ConundrumLogicToken::String(s) => Value::String(s.0.clone()),
        ConundrumLogicToken::Bool(b) => Value::Bool(b.0),
        ConundrumLogicToken::Array(a) => Value::Array(a.0.iter().map(from_token).collect()),
        ConundrumLogicToken::Object(o) => object_to_json(o),
        ConundrumLogicToken::NdArray(a) => a.array().map_or(Value::Null, from_array),
        ConundrumLogicToken::Function(_) | ConundrumLogicToken::Lambda(_) | ConundrumLogicToken::Expression(_) => {
            Value::Null
        }
    }
}

fn from_dynamic(value: &Dynamic) -> Value {
    // A variable that a closure uses is shared, and the checks below don't look inside.
    let value = &value.flatten_clone();
    if value.is_unit() {
        return Value::Null;
    }
    if let Ok(b) = value.as_bool() {
        return Value::Bool(b);
    }
    if let Ok(i) = value.as_int() {
        return integer(i as i64);
    }
    if let Ok(f) = value.as_float() {
        return float(f as f64);
    }
    if let Some(items) = value.read_lock::<rhai::Array>() {
        return Value::Array(items.iter().map(from_dynamic).collect());
    }
    if let Some(map) = value.read_lock::<rhai::Map>() {
        return from_map(&map);
    }
    if let Some(array) = value.read_lock::<NdArray>() {
        return from_array(&array);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::ecosystem::modules::builtin::table::{Table, TableColumn};
        if let Some(table) = value.read_lock::<Table>() {
            return Value::Array(table.rows().iter().map(from_map).collect());
        }
        if let Some(column) = value.read_lock::<TableColumn>() {
            return Value::Array(column.values_or_blanks().iter().map(from_dynamic).collect());
        }
    }
    Value::String(format_dynamic(value).unwrap_or_default())
}

/// An array as nested lists, or just its shape when it's too large to write out.
fn from_array(array: &NdArray) -> Value {
    const MOST: usize = 100_000;
    fn nested(shape: &[usize], values: &mut impl Iterator<Item = f64>) -> Value {
        match shape {
            [] => values.next().map_or(Value::Null, float),
            [side, rest @ ..] => Value::Array((0..*side).map(|_| nested(rest, values)).collect()),
        }
    }
    match array.real() {
        Ok(numbers) if extent(array.shape()).is_some_and(|n| n <= MOST) => nested(array.shape(), &mut numbers.iter().copied()),
        _ => Value::String(array.to_string()),
    }
}

fn from_map(map: &rhai::Map) -> Value {
    Value::Object(map.iter().map(|(name, item)| (name.to_string(), from_dynamic(item))).collect::<Map<_, _>>())
}

fn integer(i: i64) -> Value {
    if i.unsigned_abs() < LARGEST_EXACT_INTEGER { Value::Number(i.into()) } else { Value::String(i.to_string()) }
}

/// NaN is how a table writes a missing number, and JSON has no infinity.
fn float(f: f64) -> Value {
    if f.is_nan() {
        return Value::Null;
    }
    Number::from_f64(f).map(Value::Number).unwrap_or_else(|| Value::String(f.to_string()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn evaluated(code: &str) -> Dynamic {
        rhai::Engine::new().eval::<Dynamic>(code).expect("Evaluates")
    }

    #[test]
    fn maps_become_json() {
        let value = evaluated("#{ name: \"steel\", runs: [#{ speed: 9.8 }, #{ speed: 2 }], done: true, note: () }");
        let expected = json!({ "name": "steel", "runs": [{ "speed": 9.8 }, { "speed": 2 }], "done": true, "note": null });
        assert_eq!(map_to_json(&value), Some(expected));
    }

    #[test]
    fn both_ways_of_reading_a_property_agree() {
        let value = evaluated("#{ b: [1, 2.5, \"x\", 'c'], a: #{ z: false } }");
        let Some(ConundrumLogicToken::Object(object)) = ConundrumLogicToken::from_dynamic(&value) else {
            panic!("Not an object");
        };
        assert_eq!(Some(object_to_json(&object)), map_to_json(&value));
    }

    #[test]
    fn numbers_json_cannot_hold() {
        let value = evaluated("#{ large: 9007199254740993, small: -4 }");
        assert_eq!(map_to_json(&value), Some(json!({ "large": "9007199254740993", "small": -4 })));
        assert_eq!(float(f64::NAN), Value::Null);
        assert_eq!(float(f64::INFINITY), json!("inf"));
    }

    #[test]
    fn only_a_map_will_do() {
        assert_eq!(map_to_json(&evaluated("[1, 2]")), None);
        assert_eq!(map_to_json(&evaluated("\"text\"")), None);
    }
}
