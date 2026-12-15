use crate::parsers::markdown::table::table_types::TableCellAlignment;

#[typeshare::typeshare]
#[derive(Debug, Default, serde::Serialize, serde::Deserialize, Clone)]
pub enum MarkdownTableAlignmentCell {
    #[default]
    Default,
    Left,
    Right,
    Center,
}

impl MarkdownTableAlignmentCell {
    /// `---`, `:---`, `---:` or `:---:`.
    pub fn from_source(source: &str) -> Option<Self> {
        let left = source.starts_with(':');
        let right = source.ends_with(':');
        let dashes = source.strip_prefix(':').unwrap_or(source);
        let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
        if dashes.is_empty() || !dashes.chars().all(|c| c == '-') {
            return None;
        }
        Some(match (left, right) {
            (true, true) => Self::Center,
            (true, false) => Self::Left,
            (false, true) => Self::Right,
            (false, false) => Self::Default,
        })
    }

    pub fn to_cell_alignment_enum(&self) -> TableCellAlignment {
        match self {
            Self::Default => TableCellAlignment::Default,
            Self::Right => TableCellAlignment::Right,
            Self::Left => TableCellAlignment::Left,
            Self::Center => TableCellAlignment::Center,
        }
    }
}
