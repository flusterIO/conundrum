#[cfg(not(target_arch = "wasm32"))]
use polars::prelude::*;
use std::{ops::Index, sync::Arc};

use crate::{
    ecosystem::dataframe::cdrm_dataframe::CDRMDataFrame,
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
                markdown_table_row_template::MarkdownTableRowTemplate,
                markdown_table_template::MarkdownTableTemplate,
            },
            markdown_table_alignment_row::MarkdownTableAlignmentRow,
            markdown_table_heading_row::MarkdownTableHeadingRow,
            markdown_table_cell::{MarkdownTableCell, cell_children},
            markdown_table_heading_cell::MarkdownTableHeadingCell,
            markdown_table_row::MarkdownTableRow,
            split_row::split_row,
            table_cell_data::TableCellData,
        },
        parser_trait::ConundrumParser,
    },
};
use askama::Template;
use serde::Serialize;
use winnow::error::ErrMode;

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
        let widths: Vec<usize> = (0..column_count)
            .map(|i| {
                all_rows
                    .iter()
                    .filter_map(|r| r.get(i))
                    .map(|c| c.chars().count())
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let lines: Vec<String> = all_rows
            .iter()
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
        Ok(crate::output::text::markdown_format::block(
            &lines.join("\n"),
        ))
    }
}

impl crate::lang::runtime::traits::markdown_component_result::MarkdownComponentResult
    for MarkdownTable
{
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        use crate::parsers::markdown::table::markdown_table_alignment_cell::MarkdownTableAlignmentCell;
        let (heading, rows) = self.rendered_cells(res)?;
        let row_string = |cells: &Vec<String>| format!("| {} |", cells.join(" | "));
        let alignment = self
            .alignment
            .cells()
            .iter()
            .map(|a| {
                match a {
                    MarkdownTableAlignmentCell::Default => "---",
                    MarkdownTableAlignmentCell::Left => ":---",
                    MarkdownTableAlignmentCell::Right => "---:",
                    MarkdownTableAlignmentCell::Center => ":---:",
                }
                .to_string()
            })
            .collect::<Vec<String>>();
        let mut lines = vec![row_string(&heading), row_string(&alignment)];
        lines.extend(rows.iter().map(row_string));
        Ok(crate::output::text::markdown_format::block(
            &lines.join("\n"),
        ))
    }
}

impl MarkdownTable {
    /// The heading and body cells, rendered for the current target and made safe for a
    /// Markdown cell.
    pub fn rendered_cells(
        &self,
        res: ArcState,
    ) -> ConundrumModalResult<(Vec<String>, Vec<Vec<String>>)> {
        use crate::output::text::markdown_format::table_cell;
        let heading = self
            .heading
            .cells()
            .iter()
            .map(|c| c.data.render(Arc::clone(&res)).map(|s| table_cell(&s)))
            .collect::<ConundrumModalResult<Vec<String>>>()?;
        let rows = self
            .rows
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

    /// A column is numeric only if all its cells are; otherwise it holds their text. Repeated
    /// or empty headings get a number, since a dataframe's names must differ.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn to_dataframe(&self, state: ArcState) -> ConundrumModalResult<CDRMDataFrame> {
        let mut names = std::collections::HashSet::new();
        let mut columns = Vec::new();
        for (i, heading) in self.heading.0.iter().enumerate() {
            let title = heading.data.render(Arc::clone(&state))?;
            let mut name = title.clone();
            let mut n = i + 1;
            while name.is_empty() || !names.insert(name.clone()) {
                name = format!("{} {}", title, n).trim().to_string();
                n += 1;
            }

            let cells: Vec<&TableCellData> = self.rows.iter().map(|row| &row.0.index(i).data).collect();
            let all_numbers = cells.iter().all(|c| matches!(c, TableCellData::Numeric(_)));
            let values = cells
                .iter()
                .map(|c| {
                    if all_numbers {
                        c.to_polars_value(Arc::clone(&state))
                    } else {
                        c.render(Arc::clone(&state))
                            .map(|s| AnyValue::StringOwned(s.into()))
                    }
                })
                .collect::<ConundrumModalResult<Vec<_>>>()?;
            // Not strict: integers and decimals in one column become decimals.
            let series = Series::from_any_values(PlSmallStr::from_str(&name), &values, false)
                .map_err(|e| ErrMode::Cut(ConundrumErrorVariant::TableError(format!("{:?}", e))))?;
            columns.push(Column::from(series));
        }
        DataFrame::new_infer_height(columns)
            .map(CDRMDataFrame)
            .map_err(|e| ErrMode::Cut(ConundrumErrorVariant::TableError(format!("{:?}", e))))
    }

    #[cfg(target_arch = "wasm32")]
    pub fn to_dataframe(&self, _state: ArcState) -> ConundrumModalResult<CDRMDataFrame> {
        Ok(CDRMDataFrame::empty())
    }
}

/// A real `<table>` inside `<cdrm-table>`: the cells are already rendered (math included), and
/// the web component adds sorting and filtering on top of them.
impl HtmlJsComponentResult for MarkdownTable {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_template(res)?.render().map_err(|e| {
            log::error!("Error: {:#?}", e);
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(
                ConundrumError::general_render_error(),
            ))
        })
    }
}

impl ConundrumComponentResult for MarkdownTable {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_html_js_component(res)
    }
}

/// The cells of the line at the start of `rest`, moving past it, if it's a table's line.
fn take_row<'a>(rest: &mut &'a str) -> Option<Vec<&'a str>> {
    let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
    let cells = split_row(line)?;
    *rest = after;
    Some(cells)
}

/// A table is a heading line, a rule line with as many cells, and any number of rows, each
/// starting with `|`. Rows are padded or cut to the heading's width, as in GitHub's Markdown.
impl ConundrumParser<MarkdownTable> for MarkdownTable {
    fn parse_input_string(input: &mut ConundrumInput) -> ConundrumModalResult<MarkdownTable> {
        let not_a_table = || {
            ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_message("Not a table."),
            ))
        };
        let mut rest = input.input;
        let heading = take_row(&mut rest).ok_or_else(not_a_table)?;
        let alignment = take_row(&mut rest)
            .filter(|cells| cells.len() == heading.len())
            .and_then(|cells| MarkdownTableAlignmentRow::from_cells(&cells))
            .ok_or_else(not_a_table)?;
        let mut body = Vec::new();
        while let Some(cells) = take_row(&mut rest) {
            body.push(cells);
        }

        // Cells are parsed only now that this is known to be a table: parsing them records
        // links and components.
        let state = &input.state;
        let heading = heading
            .into_iter()
            .map(|source| {
                Ok(MarkdownTableHeadingCell {
                    data: TableCellData::Conundrum(cell_children(source, Arc::clone(state))?),
                })
            })
            .collect::<ConundrumModalResult<Vec<_>>>()?;
        let columns = heading.len();
        let rows = body
            .into_iter()
            .map(|mut cells| {
                if cells.len() > columns && cells[columns..].iter().any(|c| !c.is_empty()) {
                    state.write_arc().push_warning(ConundrumError::from_msg_and_details(
                        "Table Warning",
                        format!(
                            "A table row has more cells than its heading, so these aren't shown: {}",
                            cells[columns..].join(" | ")
                        )
                        .as_str(),
                    ));
                }
                cells.resize(columns, "");
                cells
                    .into_iter()
                    .map(|source| MarkdownTableCell::from_source(source, Arc::clone(state)))
                    .collect::<ConundrumModalResult<Vec<_>>>()
                    .map(MarkdownTableRow)
            })
            .collect::<ConundrumModalResult<Vec<_>>>()?;

        input.input = rest;
        Ok(MarkdownTable {
            heading: MarkdownTableHeadingRow(heading),
            alignment,
            rows,
        })
    }

    fn matches_first_char(char: char) -> bool {
        char == '|'
    }
}

impl HTMLTemplatePossiblyRepresentable<MarkdownTableTemplate> for MarkdownTable {
    fn to_template(&self, state: ArcState) -> ConundrumModalResult<MarkdownTableTemplate> {
        let alignment_map = self.alignment.to_col_map();
        let heading_cells = self
            .heading
            .to_heading_cell_templates(Arc::clone(&state), &alignment_map)?;
        let rows = self
            .rows
            .iter()
            .map(|row| row.to_template(Arc::clone(&state), &alignment_map))
            .collect::<ConundrumModalResult<Vec<MarkdownTableRowTemplate>>>()?;
        Ok(MarkdownTableTemplate {
            heading_cells,
            rows,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    /// The component docs' Reference tables have an empty header row.
    #[test]
    fn parses_a_table_with_empty_header_cells() {
        let mut input = wrap_test_conundrum_content(
            "| | |\n| --- | --- |\n| Names | `Logic` |\n| Placement | Block |\n",
        );
        let table = MarkdownTable::parse_input_string(&mut input).expect("Parses the table");
        assert_eq!(table.rows.len(), 2);
        assert!(
            input.input.is_empty(),
            "Consumes the whole table: {:?}",
            input.input
        );
    }

    #[test]
    fn a_dataframe_survives_mixed_columns_and_repeated_headings() {
        let mut input = wrap_test_conundrum_content(
            "| n | n | |\n| - | - | - |\n| 1 | 1 | a |\n| two | 2.5 | b |\n",
        );
        let table = MarkdownTable::parse_input_string(&mut input).expect("Parses the table");
        let df = table.to_dataframe(Arc::clone(&input.state)).expect("Makes a dataframe");
        assert_eq!(df.0.shape(), (2, 3));
    }

    #[test]
    fn rows_stop_at_the_line_end() {
        let mut input =
            wrap_test_conundrum_content("| a | b |\n| --- | --- |\n| 1 | 2 |\n\nAfter the table.");
        let table = MarkdownTable::parse_input_string(&mut input).expect("Parses the table");
        assert_eq!(table.rows.len(), 1);
        assert_eq!(input.input.trim(), "After the table.");
    }
}
