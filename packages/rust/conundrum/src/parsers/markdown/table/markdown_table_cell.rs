use std::sync::Arc;

use winnow::{Parser, token::take_while};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::ui_types::children::Children,
        runtime::{
            parse_inline_elements::parse_inline_element,
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                conundrum_template::HTMLTemplatePossiblyRepresentableWithParam,
            },
        },
    },
    parsers::{
        conundrum::{
            conundrum_logic_parser::ConundrumLogicParser,
            logic::number::conundrum_number::ConundrumNumber,
        },
        markdown::table::{
            html_templates::markdown_table_cell_template::MarkdownTableCellTemplate,
            split_row::unescape_code_pipes, table_cell_data::TableCellData,
            table_types::TableCellAlignment,
        },
    },
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTableCell {
    pub data: TableCellData,
}

/// Parses a cell's source as inline content.
pub fn cell_children(source: &str, state: ArcState) -> ConundrumModalResult<Children> {
    let source = unescape_code_pipes(source);
    let mut input = ConundrumInput { input: &source,
                                     state };
    let mut elements = Vec::new();
    let mut after_word = false;
    while !input.input.is_empty() {
        // An underscore inside a word (`my_var`) is part of the word, never emphasis.
        if after_word && input.input.starts_with('_') {
            let run: &str = take_while(1.., '_').parse_next(&mut input)?;
            elements.push(ParsedElement::Text(run.to_string()));
            continue;
        }
        let before = input.input;
        elements.push(parse_inline_element(&mut input)?);
        after_word = before[..before.len() - input.input.len()].ends_with(char::is_alphanumeric);
    }
    Ok(Children(elements))
}

/// A number, but only when printing it gives back exactly what was written, so `3.50`, `007` and
/// `1e6` are shown as typed.
fn as_number(source: &str, state: ArcState) -> Option<ConundrumNumber> {
    let mut input = ConundrumInput { input: source,
                                     state };
    let number = ConundrumNumber::parse_conundrum.parse_next(&mut input)
                                                 .ok()?;
    (input.input.is_empty() && number.to_string() == source).then_some(number)
}

impl MarkdownTableCell {
    pub fn from_source(source: &str, state: ArcState) -> ConundrumModalResult<Self> {
        let data = match as_number(source, Arc::clone(&state)) {
            Some(number) => TableCellData::Numeric(number),
            None => TableCellData::Conundrum(cell_children(source, state)?),
        };
        Ok(MarkdownTableCell { data })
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
