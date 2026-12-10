//! Arrow functions in component properties, run with Rhai:
//!
//! ```conundrum
//! <LinePlot y={(x) => sin(x) / x} />
//! <SurfacePlot z={(x, y) => { let r = x * x + y * y; exp(-r) }} />
//! ```
//!
//! The body is Rhai, not JavaScript. It can call any function defined in the note's `<Logic>`
//! blocks.

use serde::{Deserialize, Serialize};
use winnow::{
    Parser,
    combinator::separated,
    stream::{AsChar, Stream},
    token::{literal, take, take_while},
};

use crate::{
    lang::runtime::{
        state::{
            conundrum_error::ConundrumError,
            conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
        },
        traits::{conundrum_input::ArcState, conundrum_input::ConundrumInput, fluster_component_result::ConundrumComponentResult},
    },
    parsers::parser_components::consume_white_space::consume_white_space,
};

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct LogicLambda {
    pub params: Vec<String>,
    /// The body as written: an expression, or a `{ … }` block.
    pub body: String,
}

impl LogicLambda {
    /// A Rhai function definition with this lambda's parameters and body.
    pub fn to_rhai_fn(&self, name: &str) -> String {
        let body = self.body.trim();
        let block = if body.starts_with('{') && body.ends_with('}') {
            body.to_string()
        } else {
            format!("{{ {} }}", body)
        };
        format!("fn {}({}) {}", name, self.params.join(", "), block)
    }

    /// The lambda as written, for text output.
    pub fn source(&self) -> String {
        format!("({}) => {}", self.params.join(", "), self.body.trim())
    }
}

impl ConundrumComponentResult for LogicLambda {
    fn to_conundrum_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("{{{}}}", self.source()))
    }
}

fn identifier<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<&'a str> {
    take_while(1.., |c: char| c.is_alphanumeric() || c == '_').verify(|s: &str| {
                                                                   s.chars().next().is_some_and(|c| !c.is_dec_digit())
                                                               })
                                                               .parse_next(input)
}

/// Parses `(a, b) => body`, stopping before the `}` that closes the surrounding property.
pub fn logic_lambda(input: &mut ConundrumInput) -> ConundrumModalResult<LogicLambda> {
    let start = input.input.checkpoint();
    let result = (|input: &mut ConundrumInput| -> ConundrumModalResult<LogicLambda> {
        '('.parse_next(input)?;
        consume_white_space(0..).parse_next(input)?;
        let params: Vec<&str> =
            separated(0.., (consume_white_space(0..), identifier, consume_white_space(0..)).map(|(_, id, _)| id), ',')
                .parse_next(input)?;
        consume_white_space(0..).parse_next(input)?;
        ')'.parse_next(input)?;
        consume_white_space(0..).parse_next(input)?;
        literal("=>").parse_next(input)?;
        consume_white_space(0..).parse_next(input)?;

        let body_len = body_length(input.input).ok_or_else(|| {
                           winnow::error::ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_message("An arrow function's body is missing or unbalanced."),
            ))
                       })?;
        let body: &str = take(body_len).parse_next(input)?;
        Ok(LogicLambda { params: params.into_iter().map(String::from).collect(),
                         body: body.trim().to_string() })
    })(input);
    if result.is_err() {
        input.input.reset(&start);
    }
    result
}

/// Parses a Rhai closure, `|a, b| body`, as an arrow function would be, stopping before the `}`
/// that closes the surrounding property.
pub fn logic_closure(input: &mut ConundrumInput) -> ConundrumModalResult<LogicLambda> {
    let start = input.input.checkpoint();
    let result = (|input: &mut ConundrumInput| -> ConundrumModalResult<LogicLambda> {
        '|'.parse_next(input)?;
        let params: Vec<&str> =
            separated(0.., (consume_white_space(0..), identifier, consume_white_space(0..)).map(|(_, id, _)| id), ',')
                .parse_next(input)?;
        consume_white_space(0..).parse_next(input)?;
        '|'.parse_next(input)?;
        consume_white_space(0..).parse_next(input)?;
        let body_len = body_length(input.input).ok_or_else(|| {
                           winnow::error::ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_message("A closure's body is missing or unbalanced."),
            ))
                       })?;
        let body: &str = take(body_len).parse_next(input)?;
        Ok(LogicLambda { params: params.into_iter().map(String::from).collect(),
                         body: body.trim().to_string() })
    })(input);
    if result.is_err() {
        input.input.reset(&start);
    }
    result
}

/// A Rhai expression in a component property, evaluated with the note's `<Logic>` variables in
/// scope: `x={x}`, `x={linspace(0.0, Const::c, 50)}`, `y={x.map(|v| f(v))}`.
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct LogicExpression {
    /// The expression as written.
    pub source: String,
    /// Why it couldn't be evaluated, once something tried.
    #[serde(default)]
    pub error: Option<String>,
}

impl ConundrumComponentResult for LogicExpression {
    fn to_conundrum_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("{{{}}}", self.source))
    }
}

/// Parses everything up to the `}` that closes the surrounding property as a Rhai expression.
pub fn logic_expression(input: &mut ConundrumInput) -> ConundrumModalResult<LogicExpression> {
    let len = body_length(input.input).ok_or_else(|| {
                  winnow::error::ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
            ConundrumError::from_message("A property's expression is missing or unbalanced."),
        ))
              })?;
    let source: &str = take(len).parse_next(input)?;
    Ok(LogicExpression { source: source.trim().to_string(),
                         error: None })
}

/// The length in chars of a body that ends right before an unmatched `}` (or the end of input),
/// skipping over strings and nested brackets. `None` if the body is empty or unbalanced.
fn body_length(s: &str) -> Option<usize> {
    let mut depth: i32 = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut count = 0usize;
    for c in s.chars() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else {
            match c {
                '"' | '`' | '\'' => quote = Some(c),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' => {
                    depth -= 1;
                    if depth < 0 {
                        return None;
                    }
                }
                '}' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
        count += 1;
    }
    if depth != 0 || quote.is_some() || s.chars().take(count).all(char::is_whitespace) {
        None
    } else {
        Some(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    #[test]
    fn parses_an_expression_body() {
        let mut input = wrap_test_conundrum_content("(x) => sin(x) / x}");
        let lambda = logic_lambda(&mut input).expect("Parses the lambda");
        assert_eq!(lambda.params, vec!["x".to_string()]);
        assert_eq!(lambda.body, "sin(x) / x");
        assert_eq!(input.input, "}");
    }

    #[test]
    fn parses_a_block_body_with_nested_braces() {
        let mut input = wrap_test_conundrum_content("(a, b) => { if a > b { a } else { b } }}");
        let lambda = logic_lambda(&mut input).expect("Parses the lambda");
        assert_eq!(lambda.params, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(lambda.body, "{ if a > b { a } else { b } }");
        assert_eq!(lambda.to_rhai_fn("f"), "fn f(a, b) { if a > b { a } else { b } }");
    }

    #[test]
    fn leaves_other_values_alone() {
        let mut input = wrap_test_conundrum_content("(true, 3) => {}");
        assert!(logic_lambda(&mut input).is_err());
    }
}
