use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumIter};

/// The categories a component is listed under, mirroring `ComponentCategory` in
/// TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumIter)]
pub enum ComponentCategory {
    #[serde(rename = "Layout")]
    #[strum(to_string = "Layout")]
    Layout,
    #[serde(rename = "Attention")]
    #[strum(to_string = "Attention")]
    Attention,
    #[serde(rename = "AI")]
    #[strum(to_string = "AI")]
    Ai,
    #[serde(rename = "Search & Linking")]
    #[strum(to_string = "Search & Linking")]
    SearchAndLinking,
    #[serde(rename = "Media")]
    #[strum(to_string = "Media")]
    Media,
    #[serde(rename = "Computation")]
    #[strum(to_string = "Computation")]
    Computation,
}
