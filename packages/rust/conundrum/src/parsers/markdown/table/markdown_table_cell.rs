use std::sync::Arc;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::ui_types::children::Children,
        runtime::{
            parse_inline_elements::parse_inline_element,
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                conundrum_template::{HTMLTemplatePossiblyRepresentable, HTMLTemplatePossiblyRepresentableWithParam},
            },
        },
    },
    parsers::{
        conundrum::{conundrum_logic_parser::ConundrumLogicParser, logic::number::conundrum_number::ConundrumNumber},
        markdown::table::{
            html_templates::markdown_table_cell_template::MarkdownTableCellTemplate, table_cell_data::TableCellData,
            table_types::TableCellAlignment, table_utility_parsers::terminating_whitespace_and_table_separator,
        },
        parser_components::consume_white_space::consume_linear_space,
        parser_trait::ConundrumParser,
    },
};

use askama::Template;
use winnow::{
    Parser,
    combinator::{alt, not, preceded, repeat_till},
    stream::Stream,
    token::one_of,
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTableCell {
    pub data: TableCellData,
}

pub fn numeric_markdown_table_cell(input: &mut ConundrumInput) -> ConundrumModalResult<TableCellData> {
    let start = input.input.checkpoint();

    consume_linear_space(0..).parse_next(input).inspect_err(|_| {
                                                    input.input.reset(&start);
                                                })?;

    let n = ConundrumNumber::parse_conundrum.parse_next(input).inspect_err(|_| {
                                                                   input.input.reset(&start);
                                                               })?;
    terminating_whitespace_and_table_separator.parse_next(input).inspect_err(|_| {
                                                                     input.input.reset(&start);
                                                                 })?;
    Ok(TableCellData::Numeric(n))
}

pub fn conundrum_content_markdown_table_cell(input: &mut ConundrumInput) -> ConundrumModalResult<TableCellData> {
    let start = input.input.checkpoint();

    consume_linear_space(0..).parse_next(input).inspect_err(|_| {
                                                    input.input.reset(&start);
                                                })?;
    // A cell may be empty (`| |`), like the header of a two-column key/value table. It never
    // crosses a line break, so the space after a row's last `|` isn't read as another cell.
    let children: Children =
        repeat_till(0..,
                    preceded(not(one_of(['\n', '\r'])), parse_inline_element),
                    terminating_whitespace_and_table_separator.void())
                                     .map(|(v, _): (Vec<ParsedElement>, ())| Children(v))
                                     .parse_next(input)
                                                                                                 .inspect_err(|_| {
                                                                                                     input.input
                                                                                                        .reset(&start);
                                                                                                 })?;

    Ok(TableCellData::Conundrum(children))
}

impl ConundrumParser<MarkdownTableCell> for MarkdownTableCell {
    fn parse_input_string(input: &mut ConundrumInput) -> ConundrumModalResult<MarkdownTableCell> {
        let data = alt((numeric_markdown_table_cell, conundrum_content_markdown_table_cell)).parse_next(input)?;
        Ok(MarkdownTableCell { data })
    }

    fn matches_first_char(_: char) -> bool {
        true
    }
}

impl HTMLTemplatePossiblyRepresentableWithParam<MarkdownTableCellTemplate, TableCellAlignment> for MarkdownTableCell {
    fn to_template(&self,
                   state: ArcState,
                   param: TableCellAlignment)
                   -> ConundrumModalResult<MarkdownTableCellTemplate> {
        match &self.data {
            TableCellData::Heading(c) => {
                c.render(Arc::clone(&state)).map(|x| MarkdownTableCellTemplate::Heading(x, param.clone()))
            }
            TableCellData::Numeric(n) => Ok(MarkdownTableCellTemplate::Numeric(*n, param.clone())),
            TableCellData::Conundrum(c) => {
                c.render(Arc::clone(&state)).map(|x| MarkdownTableCellTemplate::Content(x, param.clone()))
            }
        }
    }
}
