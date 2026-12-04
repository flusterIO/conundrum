use std::sync::Arc;

use crate::{
    lang::runtime::{
        state::{
            conundrum_error::ConundrumError,
            conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
        },
        traits::{
            conundrum_input::{ArcState, ConundrumInput},
            conundrum_template::{
                HTMLTemplatePossiblyRepresentable, HTMLTemplatePossiblyRepresentableWithParam,
            },
            fluster_component_result::ConundrumComponentResult,
            html_js_component_result::HtmlJsComponentResult,
            plain_text_component_result::PlainTextComponentResult,
        },
    },
    parsers::{
        markdown::table::{
            html_templates::{
                markdown_table_row_template::MarkdownTableRowTemplate, markdown_table_template::MarkdownTableTemplate,
            },
            markdown_table_alignment_row::MarkdownTableAlignmentRow,
            markdown_table_heading_row::MarkdownTableHeadingRow,
            markdown_table_row::MarkdownTableRow,
        },
        parser_trait::{ConundrumParser, ConundrumParserWithParam},
        parsers_shared::line_breaks::white_space_to_newline,
    },
};
use askama::Template;
use serde::Serialize;
use winnow::{Parser, combinator::repeat, error::ErrMode, stream::Stream};

#[typeshare::typeshare]
#[derive(Debug, Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTable {
    pub heading: MarkdownTableHeadingRow,
    pub alignment: MarkdownTableAlignmentRow,
    pub rows: Vec<MarkdownTableRow>,
}

impl PlainTextComponentResult for MarkdownTable {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        let (heading, rows) = self.rendered_cells(res)?;
        let mut all_rows = vec![heading];
        all_rows.extend(rows);
        let column_count = all_rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let widths: Vec<usize> = (0..column_count).map(|i| {
                                                      all_rows.iter()
                                                              .filter_map(|r| r.get(i))
                                                              .map(|c| c.chars().count())
                                                              .max()
                                                              .unwrap_or(0)
                                                  })
                                                  .collect();
        let lines: Vec<String> = all_rows.iter()
                                         .map(|row| {
                                             row.iter()
                                                .enumerate()
                                                .map(|(i, c)| format!("{:<width$}", c, width = widths[i]))
                                                .collect::<Vec<String>>()
                                                .join("  ")
                                                .trim_end()
                                                .to_string()
                                         })
                                         .collect();
        Ok(crate::output::text::markdown_format::block(&lines.join("\n")))
    }
}

impl crate::lang::runtime::traits::markdown_component_result::MarkdownComponentResult for MarkdownTable {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        use crate::parsers::markdown::table::markdown_table_alignment_cell::MarkdownTableAlignmentCell;
        let (heading, rows) = self.rendered_cells(res)?;
        let row_string = |cells: &Vec<String>| format!("| {} |", cells.join(" | "));
        let alignment = self.alignment
                            .cells()
                            .iter()
                            .map(|a| match a {
                                MarkdownTableAlignmentCell::Default => "---",
                                MarkdownTableAlignmentCell::Left => ":---",
                                MarkdownTableAlignmentCell::Right => "---:",
                                MarkdownTableAlignmentCell::Center => ":---:",
                            }.to_string())
                            .collect::<Vec<String>>();
        let mut lines = vec![row_string(&heading), row_string(&alignment)];
        lines.extend(rows.iter().map(row_string));
        Ok(crate::output::text::markdown_format::block(&lines.join("\n")))
    }
}

impl MarkdownTable {
    /// The heading and body cells, rendered for the current target and made safe for a
    /// Markdown cell.
    pub fn rendered_cells(&self, res: ArcState) -> ConundrumModalResult<(Vec<String>, Vec<Vec<String>>)> {
        use crate::output::text::markdown_format::table_cell;
        let heading = self.heading
                          .cells()
                          .iter()
                          .map(|c| c.data.render(Arc::clone(&res)).map(|s| table_cell(&s)))
                          .collect::<ConundrumModalResult<Vec<String>>>()?;
        let rows = self.rows
                       .iter()
                       .map(|row| {
                           row.cells()
                              .iter()
                              .map(|c| c.data.render(Arc::clone(&res)).map(|s| table_cell(&s)))
                              .collect::<ConundrumModalResult<Vec<String>>>()
                       })
                       .collect::<ConundrumModalResult<Vec<Vec<String>>>>()?;
        Ok((heading, rows))
    }
}

impl HtmlJsComponentResult for MarkdownTable {
    fn to_html_js_component(&self,
                            res: crate::lang::runtime::traits::conundrum_input::ArcState)
                            -> ConundrumModalResult<String> {
        let templ = self.to_template(Arc::clone(&res))?;

        templ.render().map_err(|e| {
                    eprintln!("Error: {:#?}", e);
                    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                })
    }
}

impl ConundrumComponentResult for MarkdownTable {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_html_js_component(res)
    }
}

impl ConundrumParser<MarkdownTable> for MarkdownTable {
    fn parse_input_string(input: &mut ConundrumInput) -> ConundrumModalResult<MarkdownTable> {
        let start = input.input.checkpoint();

        let (heading, col_count): (MarkdownTableHeadingRow, usize) =
            MarkdownTableHeadingRow::parse_input_string.parse_next(input).inspect_err(|_| {
                                                                              input.input.reset(&start);
                                                                          })?;

        // white_space_to_newline.void().parse_next(input).inspect_err(|_| {
        //
        // input.input.reset(&start);
        // })?;

        let alignment = MarkdownTableAlignmentRow::parse_input_string(input, col_count).inspect_err(|_| {
                                                                                           input.input.reset(&start);
                                                                                       })?;

        white_space_to_newline.void().parse_next(input).inspect_err(|_| {
                                                            input.input.reset(&start);
                                                        })?;

        let rows: Vec<MarkdownTableRow> = repeat(1.., |nested_input: &mut ConundrumInput| {
                                              MarkdownTableRow::parse_input_string(nested_input, col_count)
                                          }).parse_next(input)
                                            .inspect_err(|_| {
                                                input.input.reset(&start);
                                            })?;

        Ok(MarkdownTable { heading,
                           alignment,
                           rows })
    }

    fn matches_first_char(char: char) -> bool {
        char == '|'
    }
}

impl HTMLTemplatePossiblyRepresentable<MarkdownTableTemplate> for MarkdownTable {
    fn to_template(&self, state: ArcState) -> ConundrumModalResult<MarkdownTableTemplate> {
        let alignment_map = self.alignment.to_col_map();
        let heading_cells = self.heading.to_heading_cell_templates(Arc::clone(&state), &alignment_map)?;
        let rows = self.rows
                       .iter()
                       .map(|row| row.to_template(Arc::clone(&state), &alignment_map))
                       .collect::<ConundrumModalResult<Vec<MarkdownTableRowTemplate>>>()?;
        Ok(MarkdownTableTemplate { heading_cells,
                                   rows })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    /// The component docs' Reference tables have an empty header row.
    #[test]
    fn parses_a_table_with_empty_header_cells() {
        let mut input = wrap_test_conundrum_content("| | |\n| --- | --- |\n| Names | `Logic` |\n| Placement | Block |\n");
        let table = MarkdownTable::parse_input_string(&mut input).expect("Parses the table");
        assert_eq!(table.rows.len(), 2);
        assert!(input.input.is_empty(), "Consumes the whole table: {:?}", input.input);
    }

    #[test]
    fn rows_stop_at_the_line_end() {
        let mut input = wrap_test_conundrum_content("| a | b |\n| --- | --- |\n| 1 | 2 |\n\nAfter the table.");
        let table = MarkdownTable::parse_input_string(&mut input).expect("Parses the table");
        assert_eq!(table.rows.len(), 1);
        assert_eq!(input.input.trim(), "After the table.");
    }
}
