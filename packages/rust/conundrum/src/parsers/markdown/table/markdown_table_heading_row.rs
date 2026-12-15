use std::sync::Arc;

use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::{
            conundrum_input::{ArcState, ConundrumInput},
            conundrum_template::HTMLTemplatePossiblyRepresentableWithParam,
        },
    },
    parsers::{
        markdown::table::{
            html_templates::markdown_table_heading_cell_template::MarkdownTableHeadingCellTemplate,
            markdown_table_heading_cell::MarkdownTableHeadingCell,
            table_types::TableCellAlignmentMap,
        },
    },
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTableHeadingRow(pub Vec<MarkdownTableHeadingCell>);

impl MarkdownTableHeadingRow {
    pub fn cells(&self) -> &[MarkdownTableHeadingCell] {
        &self.0
    }

    pub fn to_heading_cell_templates(
        &self,
        state: ArcState,
        alignment_map: &TableCellAlignmentMap,
    ) -> ConundrumModalResult<Vec<MarkdownTableHeadingCellTemplate>> {
        let items = self
            .0
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                item.to_template(
                    Arc::clone(&state),
                    alignment_map.get_col_alignment_by_idx(&idx),
                )
            })
            .collect::<ConundrumModalResult<Vec<MarkdownTableHeadingCellTemplate>>>()?;
        Ok(items)
    }
}
