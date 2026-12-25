use dashmap::DashMap;
use rhai::Dynamic;
use serde::{Deserialize, Serialize};

use crate::{
    ecosystem::arrays::nd_array::NdArray,
    lang::{elements::parsed_elements::ParsedElement, lib::ui::components::academic::plotting::plot_core::plot_array::PlotArray, runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::{conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult},
    }},
    parsers::conundrum::logic::{
        array::conundrum_array::ConundrumArray, bool::boolean::ConundrumBoolean, function::conundrum_function::ConundrumFunction, lambda::{LogicExpression, LogicLambda},
        number::{conundrum_float::ConundrumFloat, conundrum_int::ConundrumInt, conundrum_number::ConundrumNumber},
        object::object::ConundrumObject,
        string::conundrum_string::ConundrumString,
    },
};

// All of the tokens that can appear in a Conundrum code block or .conundrum
// file, if one of those ever exists.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "tag", content = "content")]
pub enum ConundrumLogicToken {
    Number(ConundrumNumber),
    String(ConundrumString),
    Bool(ConundrumBoolean),
    Object(ConundrumObject),
    Function(ConundrumFunction),
    /// An arrow function whose body is Rhai, e.g. `{(x) => x ** 2}`.
    Lambda(LogicLambda),
    /// An array literal, e.g. `{[1, 2, 3]}`.
    Array(ConundrumArray),
    /// An n-dimensional array, from `array("heat-grid")` or a calculation with one.
    NdArray(PlotArray),
    /// A Rhai expression, e.g. `{x}` or `{linspace(0.0, 1.0, 50)}`, evaluated with the note's
    /// `<Logic>` variables in scope.
    Expression(LogicExpression),
}

impl ConundrumLogicToken {
    /// A Rhai value as a property token: numbers, strings (and chars), booleans, arrays and
    /// object maps (`#{a: 1}`) of them. `None` for anything else (`()`, functions, math
    /// expressions, …).
    pub fn from_dynamic(value: &Dynamic) -> Option<ConundrumLogicToken> {
        if let Ok(f) = value.as_float() {
            Some(ConundrumLogicToken::Number(ConundrumNumber::Float(ConundrumFloat(f as f64))))
        } else if let Ok(i) = value.as_int() {
            Some(ConundrumLogicToken::Number(ConundrumNumber::Int(ConundrumInt(i as i64))))
        } else if let Ok(b) = value.as_bool() {
            Some(ConundrumLogicToken::Bool(ConundrumBoolean(b)))
        } else if let Ok(c) = value.as_char() {
            Some(ConundrumLogicToken::String(ConundrumString(c.to_string())))
        } else if value.is_string() {
            Some(ConundrumLogicToken::String(ConundrumString(value.clone().into_string().ok()?)))
        } else if value.is_array() {
            let items =
                value.read_lock::<rhai::Array>()?.iter().map(ConundrumLogicToken::from_dynamic).collect::<Option<Vec<_>>>()?;
            Some(ConundrumLogicToken::Array(ConundrumArray(items)))
        } else if value.is_map() {
            let data = DashMap::new();
            for (key, item) in value.read_lock::<rhai::Map>()?.iter() {
                data.insert(key.to_string(), ParsedElement::Logic(ConundrumLogicToken::from_dynamic(item)?));
            }
            Some(ConundrumLogicToken::Object(ConundrumObject { data }))
        } else if let Some(array) = value.read_lock::<NdArray>() {
            Some(match array.real() {
                     // One without dimensions is a number.
                     Ok(numbers) if array.shape().is_empty() => {
                         ConundrumLogicToken::Number(ConundrumNumber::Float(ConundrumFloat(*numbers.first()?)))
                     }
                     _ => ConundrumLogicToken::NdArray(PlotArray::new(array.clone())),
                 })
        } else {
            Self::from_column(value)
        }
    }

    /// A table's column as a list, with NaN (which plots leave out) or blank text where a value is
    /// missing.
    #[cfg(not(target_arch = "wasm32"))]
    fn from_column(value: &Dynamic) -> Option<ConundrumLogicToken> {
        let column = value.read_lock::<crate::ecosystem::modules::builtin::table::TableColumn>()?;
        Some(ConundrumLogicToken::Array(ConundrumArray(column.values_or_blanks()
                                                             .iter()
                                                             .map(ConundrumLogicToken::from_dynamic)
                                                             .collect::<Option<Vec<_>>>()?)))
    }

    #[cfg(target_arch = "wasm32")]
    fn from_column(_: &Dynamic) -> Option<ConundrumLogicToken> {
        None
    }
}

impl ConundrumComponentResult for ConundrumLogicToken {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ConundrumLogicToken::Number(n) => n.to_conundrum_component(res),
            ConundrumLogicToken::String(s) => s.to_conundrum_component(res),
            ConundrumLogicToken::Bool(b) => b.to_conundrum_component(res),
            ConundrumLogicToken::Object(b) => b.to_conundrum_component(res),
            ConundrumLogicToken::Function(f) => f.to_conundrum_component(res),
            ConundrumLogicToken::Lambda(l) => l.to_conundrum_component(res),
            ConundrumLogicToken::Array(a) => a.to_conundrum_component(res),
            ConundrumLogicToken::NdArray(a) => Ok(a.to_string()),
            ConundrumLogicToken::Expression(e) => e.to_conundrum_component(res),
        }
    }
}
