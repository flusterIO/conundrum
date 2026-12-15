use std::sync::Arc;


use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::{
            conundrum_input::ArcState,
            conundrum_template::HTMLTemplatePossiblyRepresentableWithParam,
        },
    },
    parsers::{
        markdown::table::{
            html_templates::{
                markdown_table_cell_template::MarkdownTableCellTemplate,
                markdown_table_row_template::MarkdownTableRowTemplate,
            },
            markdown_table_cell::MarkdownTableCell,
            table_types::TableCellAlignmentMap,
        },
    },
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTableRow(pub Vec<MarkdownTableCell>);

impl HTMLTemplatePossiblyRepresentableWithParam<MarkdownTableRowTemplate, &TableCellAlignmentMap>
    for MarkdownTableRow
{
    fn to_template(
        &self,
        state: ArcState,
        param: &TableCellAlignmentMap,
    ) -> ConundrumModalResult<MarkdownTableRowTemplate> {
        let cells = self
            .0
            .iter()
            .enumerate()
            .map(|(idx, cell)| {
                cell.to_template(Arc::clone(&state), param.get_col_alignment_by_idx(&idx))
            })
            .collect::<ConundrumModalResult<Vec<MarkdownTableCellTemplate>>>()?;

        Ok(MarkdownTableRowTemplate { cells })
    }
}

impl MarkdownTableRow {
    pub fn cells(&self) -> &[MarkdownTableCell] {
        &self.0
    }
}
