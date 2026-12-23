use winnow::ascii::{line_ending, space0};
use winnow::combinator::{dispatch, eof, peek, terminated};
use winnow::token::take;
use winnow::{
    Parser,
    combinator::{alt, repeat},
    token::any,
};

use crate::lang::runtime::apply_parsed_conundrum_result::apply_parsed_conundrum_input_state;
use crate::lang::runtime::state::conundrum_error_variant::ConundrumModalResult;
use crate::lang::runtime::traits::conundrum_input::ConundrumInput;
use crate::parsers::conundrum::comment::ConundrumCommentResult;
use crate::parsers::conundrum::docs::docs_model::ParsedInspectionRequest;
use crate::parsers::conundrum::hr_with_children::hr_with_children_model::HrWithChildrenResult;
use crate::parsers::markdown::block_quote::block_quote_model::BlockQuoteResult;
use crate::parsers::markdown::bold_and_italic_text::MarkdownBoldAndItalicTextResult;
use crate::parsers::markdown::bold_text::MarkdownBoldTextResult;
use crate::parsers::markdown::code_block::code_block_model::GeneralCodeBlock;
use crate::parsers::markdown::heading::heading_model::MarkdownHeadingResult;
use crate::parsers::markdown::hr::MarkdownHorizontalRule;
use crate::parsers::markdown::inline_code::InlineCodeResult;
use crate::parsers::markdown::italic_text::MarkdownItalicTextResult;
use crate::parsers::markdown::links::markdown_image::{lone_markdown_image, markdown_image};
use crate::parsers::markdown::links::markdown_link_target::MarkdownLinkTarget;
use crate::parsers::markdown::lists::ordered::ordered_list_model::OrderedListModel;
use crate::parsers::markdown::lists::task_list::task_list_model::UnorderedTaskListModel;
use crate::parsers::markdown::lists::unordered::unordered_list_model::UnorderedListModel;
use crate::parsers::markdown::markdown_extensions::emoji::emoji_model::EmojiResult;
use crate::parsers::markdown::markdown_extensions::footnote::footnote_anchor::FootnoteAnchor;
use crate::parsers::markdown::markdown_extensions::footnote::footnote_footer::FootnoteFooter;
use crate::parsers::markdown::math::block_math::block_math_model::BlockMathResult;
use crate::parsers::markdown::math::inline_math::inline_math_model::InlineMathResult;
use crate::parsers::markdown::paragraph::paragraph_model::MarkdownParagraphResult;
use crate::parsers::markdown::strikethrough_text::MarkdownStrikeThroughTextResult;
use crate::parsers::markdown::table::markdown_table_model::MarkdownTable;
use crate::parsers::parser_trait::ConundrumParser;
use crate::parsers::react::react_component_self_closing::ReactComponentSelfClosingResult;
use crate::parsers::react::react_component_with_children::ReactComponentWithChildrenResult;
use crate::{
    lang::elements::parsed_elements::ParsedElement,
    parsers::conundrum::{inline_citation::ParsedCitation, tag::ParsedTag},
};

/// A `***` or `___` rule that is the whole line. `***text***` at the start of a line is bold and
/// italic text, not a rule followed by text.
fn whole_line_horizontal_rule<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<MarkdownHorizontalRule> {
    terminated(MarkdownHorizontalRule::parse_input_string,
               peek((space0, alt((line_ending.void(), eof.void()))))).parse_next(input)
}

/// Core recursive parser.  Returns a `ModalResult` so it can be called from
/// inside other winnow parsers (e.g. `BlockQuoteResult::parse_input_string`)
/// without a type-mismatch.
pub fn parse_elements<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<Vec<ParsedElement>> {
    let elements = parse_block_elements(input)?;
    Ok(unwrap_lone_unterminated_paragraph(elements))
}

/// Content that is one paragraph running to the end of the input, like a title, link text, a
/// string prop, or a one line quote, stays inline rather than being wrapped in a paragraph. A
/// paragraph that ends with a blank line, or one among other elements, keeps its wrapper.
fn unwrap_lone_unterminated_paragraph(mut elements: Vec<ParsedElement>) -> Vec<ParsedElement> {
    let is_blank = |e: &ParsedElement| matches!(e, ParsedElement::Text(t) if t.trim().is_empty());
    let mut non_blank = elements.iter().enumerate().filter(|(_, e)| !is_blank(e));
    let lone_paragraph = match (non_blank.next(), non_blank.next()) {
        (Some((idx, ParsedElement::MarkdownParagraph(p))), None) if p.ended_at_input_end => Some(idx),
        _ => None,
    };
    if let Some(idx) = lone_paragraph
       && let ParsedElement::MarkdownParagraph(p) = elements.remove(idx)
    {
        let mut children = p.children.0;
        children.push(*p.terminator);
        elements.splice(idx..idx, children);
    }
    elements
}

fn parse_block_elements<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<Vec<ParsedElement>> {
    let mut at_line_start: bool = true;
    repeat(0.., |input_inner: &mut ConundrumInput<'a>| -> ConundrumModalResult<ParsedElement> {
        let result =
            dispatch! {peek(take(1usize));
                "-" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                HrWithChildrenResult::parse_input_string.map(ParsedElement::HrWithChildren),
                                MarkdownHorizontalRule::parse_input_string.map(ParsedElement::Hr),
                                UnorderedTaskListModel::parse_input_string.map(ParsedElement::TaskList),
                                UnorderedListModel::parse_input_string.map(ParsedElement::UnorderedList),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
                "/" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                ConundrumCommentResult::parse_input_string.map(ParsedElement::Comment),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
                "#" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                MarkdownHeadingResult::parse_input_string.map(ParsedElement::Heading),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
                ">" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                BlockQuoteResult::parse_input_string.map(ParsedElement::BlockQuote),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
                "`" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                GeneralCodeBlock::parse_input_string.map(ParsedElement::ParsedCodeBlock),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                InlineCodeResult::parse_input_string.map(ParsedElement::InlineCode),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        alt((
                                InlineCodeResult::parse_input_string.map(ParsedElement::InlineCode),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    }
                },
                "$" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                BlockMathResult::parse_input_string.map(ParsedElement::BlockMath),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                InlineMathResult::parse_input_string.map(ParsedElement::InlineMath),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        alt((
                                BlockMathResult::parse_input_string.map(ParsedElement::BlockMath),
                                InlineMathResult::parse_input_string.map(ParsedElement::InlineMath),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    }
                },
                ":" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                EmojiResult::parse_input_string.map(ParsedElement::Emoji),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        alt((
                                EmojiResult::parse_input_string.map(ParsedElement::Emoji),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    }
                },
                "[" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                                alt((
                            FootnoteFooter::parse_input_string.map(ParsedElement::FootnoteFooter),
                            MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                            ParsedCitation::parse_input_string.map(ParsedElement::ParsedCitation),
                            ParsedTag::parse_input_string.map(ParsedElement::Tag),
                            MarkdownLinkTarget::parse_input_string.map(ParsedElement::MarkdownLink),
                            FootnoteAnchor::parse_input_string.map(ParsedElement::FootnoteAnchor),
                            any.map(|c: char| ParsedElement::Text(c.to_string()))
                                )).parse_next(x)
                    } else {
                    alt((
                            ParsedCitation::parse_input_string.map(ParsedElement::ParsedCitation),
                            ParsedTag::parse_input_string.map(ParsedElement::Tag),
                            MarkdownLinkTarget::parse_input_string.map(ParsedElement::MarkdownLink),
                            MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                            FootnoteAnchor::parse_input_string.map(ParsedElement::FootnoteAnchor),
                            any.map(|c: char| ParsedElement::Text(c.to_string()))
                    )).parse_next(x)
                    }
                },
                "!" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                lone_markdown_image,
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                markdown_image,
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        alt((
                                markdown_image,
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    }
                },
                "*" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                    alt((
                            UnorderedTaskListModel::parse_input_string.map(ParsedElement::TaskList),
                            UnorderedListModel::parse_input_string.map(ParsedElement::UnorderedList),
                            whole_line_horizontal_rule.map(ParsedElement::Hr),
                            // Bold and italic text starting a line begin a paragraph, which parses
                            // them inline. Parsing them here would leave the rest of the line
                            // outside of any paragraph.
                            MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                            MarkdownBoldAndItalicTextResult::parse_input_string.map(ParsedElement::BoldAndItalicText),
                            MarkdownHorizontalRule::parse_input_string.map(ParsedElement::Hr),
                            MarkdownBoldTextResult::parse_input_string.map(ParsedElement::BoldText),
                            MarkdownItalicTextResult::parse_input_string.map(ParsedElement::ItalicText),
                            any.map(|c: char| ParsedElement::Text(c.to_string()))
                    )).parse_next(x)
                    } else {
                    alt((
                            MarkdownBoldAndItalicTextResult::parse_input_string.map(ParsedElement::BoldAndItalicText),
                            MarkdownHorizontalRule::parse_input_string.map(ParsedElement::Hr),
                            MarkdownBoldTextResult::parse_input_string.map(ParsedElement::BoldText),
                            MarkdownItalicTextResult::parse_input_string.map(ParsedElement::ItalicText),
                            any.map(|c: char| ParsedElement::Text(c.to_string()))
                    )).parse_next(x)
                    }

                },
                "~" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                MarkdownStrikeThroughTextResult::parse_input_string.map(ParsedElement::StrikeThroughText),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        alt((
                                MarkdownStrikeThroughTextResult::parse_input_string.map(ParsedElement::StrikeThroughText),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    }
                },
                "_" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                whole_line_horizontal_rule.map(ParsedElement::Hr),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                MarkdownBoldAndItalicTextResult::parse_input_string.map(ParsedElement::BoldAndItalicText),
                                MarkdownHorizontalRule::parse_input_string.map(ParsedElement::Hr),
                                MarkdownBoldTextResult::parse_input_string.map(ParsedElement::BoldText),
                                MarkdownItalicTextResult::parse_input_string.map(ParsedElement::ItalicText),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                    alt((
                            MarkdownBoldAndItalicTextResult::parse_input_string.map(ParsedElement::BoldAndItalicText),
                            MarkdownHorizontalRule::parse_input_string.map(ParsedElement::Hr),
                            MarkdownBoldTextResult::parse_input_string.map(ParsedElement::BoldText),
                            MarkdownItalicTextResult::parse_input_string.map(ParsedElement::ItalicText),
                            MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                            any.map(|c: char| ParsedElement::Text(c.to_string()))
                    )).parse_next(x)
                    }
                },
                "<" => |x: &mut ConundrumInput<'a>| {
                    alt((
                            ReactComponentWithChildrenResult::parse_input_string.map(ParsedElement::ReactComponentWithChildren),
                            ReactComponentSelfClosingResult::parse_input_string.map(ParsedElement::ReactComponentSelfClosing),
                            MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                            any.map(|c: char| ParsedElement::Text(c.to_string()))
                    )).parse_next(x)
                },
                "\\" => |x: &mut ConundrumInput<'a>| {
                    let escaped = (take(1usize).void(),take(1usize)).map(|(_, c): (_, &str)| {
                        ParsedElement::Text(c.to_string())
                    });
                    if at_line_start {
                        alt((
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                escaped
                        )).parse_next(x)
                    } else {
                        let mut escaped = escaped;
                        escaped.parse_next(x)
                    }
                },
                "+" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                UnorderedTaskListModel::parse_input_string.map(ParsedElement::TaskList),
                                UnorderedListModel::parse_input_string.map(ParsedElement::UnorderedList),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
                "|" => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                MarkdownTable::parse_input_string.map(ParsedElement::Table),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
                _ => |x: &mut ConundrumInput<'a>| {
                    if at_line_start {
                        alt((
                                ParsedInspectionRequest::parse_input_string.map(ParsedElement::ParsedInspectionRequest),
                                OrderedListModel::parse_input_string.map(ParsedElement::OrderedList),
                                MarkdownParagraphResult::parse_input_string.map(ParsedElement::MarkdownParagraph),
                                any.map(|c: char| ParsedElement::Text(c.to_string()))
                        )).parse_next(x)
                    } else {
                        any.map(|c: char| ParsedElement::Text(c.to_string())).parse_next(x)
                    }
                },
            }.parse_next(input_inner)?;

        if matches!(&result, &ParsedElement::Text(_)) {
            at_line_start = match &result {
                ParsedElement::Text(s) => s == "\n" || s == "\r\n" || (at_line_start && (s == " " || s == "\t" || s.trim().is_empty())),
                _ => false
            };
        } else {
            at_line_start = result.is_block_level();
        }

        Ok(result)
    }).parse_next(input)
}

/// Application-level entry point.  Parses the entire input and converts any
/// winnow error into a `FlusterError` for the rest of the app.
pub fn parse_conundrum_string<'a>(input: &'a mut ConundrumInput<'a>)
                                  -> ConundrumModalResult<(Vec<ParsedElement>, &'a mut ConundrumInput<'a>)> {
    let elements = parse_elements(input)?;
    apply_parsed_conundrum_input_state(input);
    Ok((elements, input))
}
