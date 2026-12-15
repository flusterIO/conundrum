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
            table_cell_data::TableCellData,
            table_types::TableCellAlignment,
        },
    },
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTableHeadingCell {
    pub data: TableCellData,
}

impl HTMLTemplatePossiblyRepresentableWithParam<MarkdownTableHeadingCellTemplate, TableCellAlignment>
    for MarkdownTableHeadingCell
{
    fn to_template(&self,
                   state: ArcState,
                   params: TableCellAlignment)
                   -> ConundrumModalResult<MarkdownTableHeadingCellTemplate> {
        Ok(MarkdownTableHeadingCellTemplate { content: self.data.render(Arc::clone(&state))?,
                                              alignment: params })
    }
}
