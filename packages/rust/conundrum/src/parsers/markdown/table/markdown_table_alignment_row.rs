use crate::parsers::markdown::table::{
    markdown_table_alignment_cell::MarkdownTableAlignmentCell,
    table_types::{TableCellAlignment, TableCellAlignmentMap},
};

use dashmap::DashMap;

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MarkdownTableAlignmentRow(pub Vec<MarkdownTableAlignmentCell>);

impl MarkdownTableAlignmentRow {
    /// The row under the heading (`| :--- | ---: |`), if these cells make one.
    pub fn from_cells(cells: &[&str]) -> Option<Self> {
        cells.iter()
             .map(|cell| MarkdownTableAlignmentCell::from_source(cell))
             .collect::<Option<Vec<_>>>()
             .map(Self)
    }

    pub fn cells(&self) -> &[MarkdownTableAlignmentCell] {
        &self.0
    }

    pub fn to_col_map(&self) -> TableCellAlignmentMap {
        let m: DashMap<usize, TableCellAlignment> = DashMap::new();
        self.0.iter().enumerate().for_each(|(idx, cell)| {
            m.insert(idx, cell.to_cell_alignment_enum());
        });
        TableCellAlignmentMap::new(m)
    }
}
