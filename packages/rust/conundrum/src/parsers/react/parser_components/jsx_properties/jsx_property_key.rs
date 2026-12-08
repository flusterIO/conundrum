use winnow::{
    Parser,
    ascii::alphanumeric0,
    stream::{AsChar, Stream},
    token::take_while,
};

use crate::lang::runtime::{
    state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput,
};

/// A JSX property's key: a letter, then any letters and digits (`y`, `y2`, `xMin`).
///
/// Single letter keys matter: plots take `x`, `y` and `z`. Requiring a second character made
/// `<LinePlot y={…} />` fail to parse as a component, so it reached the page as raw HTML.
pub fn jsx_property_key(input: &mut ConundrumInput) -> ConundrumModalResult<String> {
    let start = input.input.checkpoint();
    let first_char = take_while(1, AsChar::is_alpha).parse_next(input).inspect_err(|_| {
                                                                           input.input.reset(&start);
                                                                       })?;
    let rest_of_key = alphanumeric0.parse_next(input).inspect_err(|_| {
                                                          input.input.reset(&start);
                                                      })?;

    Ok(format!("{}{}", first_char, rest_of_key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    fn key(content: &str) -> Option<String> {
        let mut input = wrap_test_conundrum_content(content);
        jsx_property_key.parse_next(&mut input).ok()
    }

    #[test]
    fn parses_single_letter_keys() {
        assert_eq!(key("y={x}").as_deref(), Some("y"));
        assert_eq!(key("y2={x}").as_deref(), Some("y2"));
        assert_eq!(key("xMin={0}").as_deref(), Some("xMin"));
        assert_eq!(key("2y={x}"), None);
    }
}
