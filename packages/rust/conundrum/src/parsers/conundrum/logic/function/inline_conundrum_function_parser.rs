use winnow::{
    Parser,
    combinator::separated,
    stream::Stream,
    token::{literal, take_till},
};

use crate::{
    lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    parsers::{
        conundrum::logic::function::conundrum_function::ConundrumFunction,
        javascript::{
            function::javascript_function_parameter::javascript_function_parameter,
            parsed_javascript_elements::ParsedJavascriptElement,
        },
        parser_components::white_space_delimited::white_space_delimited,
    },
};

pub fn conundrum_inline_function(input: &mut ConundrumInput) -> ConundrumModalResult<ConundrumFunction> {
    white_space_delimited(|input_inner| {
        let start = input_inner.input.checkpoint();
        let _ = '('.parse_next(input_inner).inspect_err(|_| {
                                                input_inner.input.reset(&start);
                                            })?;
        let function_arguments: Vec<ParsedJavascriptElement> =
            separated(0.., white_space_delimited(javascript_function_parameter), ',').parse_next(input_inner)
                                                                                     .inspect_err(|_| {
                                                                                         input_inner.input
                                                                                                    .reset(&start);
                                                                                     })?;
        let _ = ')'.parse_next(input_inner).inspect_err(|_| {
                                                input_inner.input.reset(&start);
                                            })?;

        let _ = white_space_delimited(|i| {
literal("=>").parse_next(i)
        }).parse_next(input_inner)
                                                            .inspect_err(|_| {
                                                                input_inner.input.reset(&start);
                                                            })?;

        let _ = '{'.parse_next(input_inner).inspect_err(|_| {
                                                input_inner.input.reset(&start);
                                            })?;

        // let js_string = compile_javascript...
        let buggy_function_body = take_till(0.., |c| c == '}').parse_next(input_inner)
                                                              .inspect_err(|_| {
                                                                  input_inner.input.reset(&start);
                                                              })?;

        let _ = '}'.parse_next(input_inner).inspect_err(|_| {
                                                input_inner.input.reset(&start);
                                            })?;

        Ok(ConundrumFunction { parameters: function_arguments,
                               javascript_body: buggy_function_body.to_string() })
    }).parse_next(input)
}
