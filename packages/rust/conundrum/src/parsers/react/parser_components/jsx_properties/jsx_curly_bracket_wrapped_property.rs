use winnow::{
    Parser,
    combinator::{alt, delimited},
    stream::Stream,
    token::take_till,
};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    },
    parsers::{
        conundrum::{
            conundrum_logic_parser::ConundrumLogicParser,
            logic::{
                lambda::{LogicExpression, logic_closure, logic_expression, logic_lambda},
                string::conundrum_string::ConundrumString,
                token::ConundrumLogicToken,
            },
        },
        javascript::object::javascript_key_value_pair::JavascriptObjectKeyValuePair,
        parser_components::consume_white_space::consume_white_space,
        react::parser_components::jsx_properties::jsx_property_key::jsx_property_key,
    },
};

/// Returns the object key and the bracketed content in a tuple, in that order.
/// This will absolutely break if the content can contain a `}`, like a string
/// or an object. This really works for numbers only, and is only still here as
/// some left-over from when I had even less of an idea about what I was doing.
pub fn jsx_curly_bracket_wrapped_property(input: &mut ConundrumInput) -> ConundrumModalResult<(String, String)> {
    let (key, _, bracketed_content) =
        (jsx_property_key, '=', delimited('{', take_till(0.., |c| c == '}'), '}')).parse_next(input)?;
    Ok((key, bracketed_content.trim().to_string()))
}

// RESUME: THis is the error. Come back here and fis this so the object parser
// works after fixing website's fucing math error.
pub fn jsx_curly_bracket_property<T>(mut parser: impl Fn(&mut ConundrumInput) -> ConundrumModalResult<T>)
                                     -> impl FnMut(&mut ConundrumInput) -> ConundrumModalResult<(String, T)> {
    move |input| {
        let start = input.input.checkpoint();
        let key = jsx_property_key.parse_next(input).inspect_err(|_| {
                                                         input.input.reset(&start);
                                                     })?;
        '='.void().parse_next(input).inspect_err(|_| {
                                         input.input.reset(&start);
                                     })?;
        '{'.void().parse_next(input).inspect_err(|_| {
                                         input.input.reset(&start);
                                     })?;
        consume_white_space(0..).parse_next(input).inspect_err(|_| {
                                                       input.input.reset(&start);
                                                   })?;
        let t = parser.parse_next(input).inspect_err(|_| {
                                             input.input.reset(&start);
                                         })?;

        consume_white_space(0..).parse_next(input).inspect_err(|_| {
                                                       input.input.reset(&start);
                                                   })?;
        '}'.void().parse_next(input).inspect_err(|_| {
                                         input.input.reset(&start);
                                     })?;
        Ok((key, t))
    }
}

/// Reads a `{…}` property as Rhai.
///
/// - A function, `{(x) => x * x}` or `{|x| x * x}`, is kept as written, to be called later (a
///   plot samples it).
/// - Anything else is evaluated now, with the variables and functions of the `<Logic>` blocks
///   above it in scope: `{3}`, `{"text"}`, `{[1, 2]}`, `{#{a: 1}}`, `{x}`, `{linspace(0.0, 1.0, 50)}`.
///   An expression that fails keeps its error, for the component to report.
fn rhai_property(input: &mut ConundrumInput) -> ConundrumModalResult<ConundrumLogicToken> {
    let start = input.input.checkpoint();
    // A function only when it's the whole value.
    if let Ok(lambda) = alt((logic_lambda, logic_closure)).parse_next(input) {
        if input.input.trim_start().starts_with('}') {
            return Ok(ConundrumLogicToken::Lambda(lambda));
        }
    }
    input.input.reset(&start);
    // `{'some text'}` was always allowed; Rhai reads single quotes as one character.
    if input.input.starts_with('\'') {
        if let Ok(s) = ConundrumString::parse_conundrum(input) {
            if input.input.trim_start().starts_with('}') {
                return Ok(ConundrumLogicToken::String(s));
            }
        }
        input.input.reset(&start);
    }
    let expression = logic_expression.parse_next(input).inspect_err(|_| {
                                                            input.input.reset(&start);
                                                        })?;
    let runtime = input.state.read_arc().logic.clone();
    let error = match runtime.eval_expression(&expression.source) {
        Ok(value) => match ConundrumLogicToken::from_dynamic(&value) {
            Some(token) => return Ok(token),
            // `<Table>` looks these up itself.
            None if is_table(&value) => format!("`{}` is a table, which only `<Table data={{{}}} />` can show. Use a column, like `{}[\"name\"]`.",
                                                expression.source, expression.source, expression.source),
            None => format!("`{}` gave {}, which isn't a number, text, a list or a map.",
                            expression.source,
                            value.type_name()),
        },
        Err(e) => e,
    };
    Ok(ConundrumLogicToken::Expression(LogicExpression { error: Some(error),
                                                         ..expression }))
}

#[cfg(not(target_arch = "wasm32"))]
fn is_table(value: &rhai::Dynamic) -> bool {
    value.read_lock::<crate::ecosystem::modules::builtin::table::Table>().is_some()
}

#[cfg(target_arch = "wasm32")]
fn is_table(_: &rhai::Dynamic) -> bool {
    false
}

pub fn any_curly_bracket_jsx_property(input: &mut ConundrumInput)
                                      -> ConundrumModalResult<JavascriptObjectKeyValuePair> {
    let (key, em) = jsx_curly_bracket_property(rhai_property).parse_next(input)?;

    Ok(JavascriptObjectKeyValuePair { key,
                                      value: Box::new(ParsedElement::Logic(em)) })
}
