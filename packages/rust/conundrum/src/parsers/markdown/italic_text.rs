use serde::{Deserialize, Serialize};
use std::sync::Arc;
use winnow::{
    Parser,
    combinator::{alt, delimited},
    error::ErrMode,
    stream::Stream,
    token::take_while,
};

use crate::{
    lang::{
        lib::{ui::ui_types::children::Children},
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                html_js_component_result::HtmlJsComponentResult,
                markdown_component_result::MarkdownComponentResult,
                mdx_component_result::MdxComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    parsers::parser_trait::ConundrumParser,
};

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MarkdownItalicTextResult {
    pub children: Children,
}

impl HtmlJsComponentResult for MarkdownItalicTextResult {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let children_string = self.children.render(res)?;
        Ok(format!("<span class=\"italic\">{}</span>", children_string))
    }
}

impl MarkdownComponentResult for MarkdownItalicTextResult {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("_{}_", self.children.render(res)?))
    }
}

impl PlainTextComponentResult for MarkdownItalicTextResult {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.children.render(res)
    }
}

impl MdxComponentResult for MarkdownItalicTextResult {
    fn to_mdx_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("<span className=\"italic\">{}</span>", self.children.render(res)?))
    }
}

/// `_text_`, where the closing `_` isn't followed by a letter or digit, so names such as
/// `user_id and created_at` are left alone.
fn underscore_emphasis<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<&'a str> {
    let start = input.input.checkpoint();
    '_'.parse_next(input)?;
    let text = input.input;
    let line = &text[..text.find('\n').unwrap_or(text.len())];
    let close = line.match_indices('_')
                    .map(|(i, _)| i)
                    .find(|&i| i > 0 && !line[i + 1..].starts_with(char::is_alphanumeric));
    match close {
        Some(end) => {
            let content = input.input.next_slice(end);
            input.input.next_slice(1);
            Ok(content)
        }
        None => {
            input.input.reset(&start);
            Err(ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_message("Not italic text."),
            )))
        }
    }
}

impl ConundrumParser<MarkdownItalicTextResult> for MarkdownItalicTextResult {
    fn parse_input_string<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<MarkdownItalicTextResult> {
        let content = alt((delimited('*', take_while(1.., |c| c != '\n' && c != '*'), '*'),
                           underscore_emphasis)).parse_next(input)?;

        let children = Children::inline_from_with_state(content, Arc::clone(&input.state))?;

        Ok(MarkdownItalicTextResult { children })
    }

    fn matches_first_char(char: char) -> bool {
        char == '$'
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    use super::*;

    #[test]
    fn markdown_italic_text_asterisk() {
        let test_input = "*My italic text*";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownItalicTextResult::parse_input_string(&mut wrapped).expect("Parses markdown link without throwing an error.");

        assert!(res.children.render(Arc::clone(&wrapped.state)).is_ok_and(|s| s == "My italic text"),
                "Finds the proper text in the markdown italic text with asterisks.");
    }

    #[test]
    fn markdown_italic_text_underscores() {
        let test_input = "_My italic text_";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownItalicTextResult::parse_input_string(&mut wrapped).expect("Parses markdown link without throwing an error.");

        assert!(res.children.render(Arc::clone(&wrapped.state)).is_ok_and(|s| s == "My italic text"),
                "Finds the proper text in the markdown italic text with asterisks.");
    }
}
