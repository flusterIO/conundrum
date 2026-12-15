use serde::{Deserialize, Serialize};
use std::sync::Arc;
use winnow::{
    Parser,
    ascii::newline,
    combinator::{alt, repeat_till},
    stream::Stream,
    token::{literal, take},
};

use crate::{
    lang::{
        lib::{ui::ui_types::children::Children},
        runtime::{
            state::conundrum_error_variant::ConundrumModalResult,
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
pub struct MarkdownBoldTextResult {
    pub children: Children,
}

impl HtmlJsComponentResult for MarkdownBoldTextResult {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("<span class=\"font-bold\">{}</span>", self.children.render(res)?))
    }
}

impl MarkdownComponentResult for MarkdownBoldTextResult {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("**{}**", self.children.render(res)?))
    }
}

impl MdxComponentResult for MarkdownBoldTextResult {
    fn to_mdx_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(format!("<span class=\"font-bold\">{}</span>", self.children.render(res)?))
    }
}

impl PlainTextComponentResult for MarkdownBoldTextResult {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.children.render(res)
    }
}

impl ConundrumParser<MarkdownBoldTextResult> for MarkdownBoldTextResult {
    fn parse_input_string<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<MarkdownBoldTextResult> {
        let start = input.input.checkpoint();
        let first_token = alt((literal("*"), literal("_"))).parse_next(input).inspect_err(|_| {
                                                                                  input.input.reset(&start);
                                                                              })?;
        let second_token = alt((literal("*"), literal("_"))).parse_next(input).inspect_err(|_| {
                                                                                   input.input.reset(&start);
                                                                               })?;

        // Ends at the closing token. Reaching the end of the line first means this isn't bold, so
        // the `**` stays text and the newline is left for the paragraph.
        let (c, _): (Vec<&str>, bool) =
            repeat_till(1..,
                        take(1usize),
                        alt(((literal(second_token), literal(first_token)).value(true), newline.value(false))))
                .verify(|(_, closed): &(Vec<&str>, bool)| *closed)
                .parse_next(input)
                .inspect_err(|_| {
                    input.input.reset(&start);
                })?;
        let content = String::from_iter(c);

        let children = Children::inline_from_with_state(content.as_str(), Arc::clone(&input.state))?;

        Ok(MarkdownBoldTextResult { children })
    }

    fn matches_first_char(char: char) -> bool {
        char == '_' || char == '*'
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    use super::*;

    #[test]
    fn markdown_bold_text_asterisk() {
        let test_input = "**My bold text**";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownBoldTextResult::parse_input_string(&mut wrapped).expect("Parses markdown link without throwing an error.");

        assert!(res.children.render(Arc::clone(&wrapped.state)).is_ok_and(|s| s == "My bold text"),
                "Finds the proper text in the markdown bold text with asterisks.");
    }

    #[test]
    fn markdown_bold_text_mixed_brackets() {
        let test_input = "_*My bold text*_";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownBoldTextResult::parse_input_string(&mut wrapped).expect("Parses markdown link without throwing an error.");

        assert!(res.children.render(Arc::clone(&wrapped.state)).is_ok_and(|s| s == "My bold text"),
                "Finds the proper text in the markdown bold text with underscores.");
    }

    #[test]
    fn markdown_bold_text_underscores() {
        let test_input = "__My bold text__";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownBoldTextResult::parse_input_string(&mut wrapped).expect("Parses markdown link without throwing an error.");

        assert!(res.children.render(Arc::clone(&wrapped.state)).is_ok_and(|s| s == "My bold text"),
                "Finds the proper text in the markdown bold text with underscores.");
    }

    #[test]
    fn returns_complete_text_on_fail() {
        let test_input = "*Some other text that will fail.";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownBoldTextResult::parse_input_string(&mut wrapped);

        assert!(res.is_err(), "Returns an error when parser fails.");

        assert!(wrapped.input == "*Some other text that will fail.",
                "Bold text parser returns the complete text when the parser fails.")
    }

    #[test]
    fn bold_stays_inline_at_the_start_of_a_paragraph() {
        use crate::lang::runtime::{
            parse_conundrum_string::parse_elements, traits::html_js_component_result::HtmlJsComponentResult,
        };
        let mut input = wrap_test_conundrum_content("**Default:** last, and more text.\n");
        let elements = parse_elements(&mut input).expect("Parses");
        let html: String = elements.iter()
                                   .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                                   .collect();
        assert!(html.contains("<span class=\"font-bold\">Default:</span> last, and more text."),
                "The bold text is plain inline text, followed by the rest of the line: {}",
                html);
    }

    fn render_document(content: &str) -> String {
        use crate::lang::runtime::{
            parse_conundrum_string::parse_elements, traits::html_js_component_result::HtmlJsComponentResult,
        };
        let mut input = wrap_test_conundrum_content(content);
        let elements = parse_elements(&mut input).expect("Parses");
        elements.iter()
                .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                .collect()
    }

    #[test]
    fn bold_starting_a_paragraph_keeps_the_whole_line_in_that_paragraph() {
        let html = render_document("Before.\n\n**To users:** you owe us nothing: not admiration.\n\nAfter.\n");
        assert!(html.contains("<p><span class=\"font-bold\">To users:</span> you owe us nothing: not admiration.</p>"),
                "A colon after a paragraph-leading bold must not open a new paragraph: {}",
                html);
    }

    #[test]
    fn inline_elements_starting_a_paragraph_stay_in_the_paragraph() {
        for (content, expected) in [("_Note:_ a: b\n\nAfter.\n", "a: b</p>"),
                                    ("`code` then: more\n\nAfter.\n", "then: more</p>"),
                                    ("~~old~~ then: more\n\nAfter.\n", "then: more</p>"),]
        {
            let html = render_document(content);
            assert!(html.starts_with("<p>") && html.contains(expected),
                    "{:?} should render as one paragraph: {}",
                    content,
                    html);
        }
    }

    #[test]
    fn a_whole_line_rule_is_still_a_rule() {
        let html = render_document("Before.\n\n***\n\nAfter.\n");
        assert!(html.contains("<hr"), "*** on its own line is a horizontal rule: {}", html);
        let html = render_document("***Both*** then: more\n\nAfter.\n");
        assert!(!html.contains("<hr") && html.starts_with("<p>"),
                "***text*** starting a line is bold and italic text in a paragraph: {}",
                html);
    }

    #[test]
    fn unclosed_bold_is_not_bold() {
        let mut wrapped = wrap_test_conundrum_content("**not bold\nnext line");
        assert!(MarkdownBoldTextResult::parse_input_string(&mut wrapped).is_err());
        assert_eq!(wrapped.input, "**not bold\nnext line");
    }
}

