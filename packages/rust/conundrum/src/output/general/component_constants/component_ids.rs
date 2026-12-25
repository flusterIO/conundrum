use std::str::FromStr;

use serde::{Deserialize, Serialize};
use strum::{EnumIter, IntoEnumIterator};
use typeshare::typeshare;

use crate::{
    embedded::in_content_documentation_id::InContentDocumentationFormat,
    lang::runtime::state::{
        conundrum_error::ConundrumError, conundrum_error_variant::ConundrumErrorVariant,
    },
};

/// From typescript to swift.
#[typeshare]
#[derive(
    strum_macros::Display,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Clone,
    Copy,
    EnumIter,
    Serialize,
    Default,
    Deserialize,
    specta::Type,
)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum EmbeddableComponentId {
    #[serde(rename = "toc")]
    #[strum(to_string = "toc")]
    Toc,
    #[serde(rename = "admonition")]
    #[strum(to_string = "admonition")]
    Admonition,
    #[serde(rename = "highlight")]
    #[strum(to_string = "highlight")]
    Hl,
    #[serde(rename = "underline")]
    #[strum(to_string = "underline")]
    Ul,
    #[serde(rename = "color")]
    #[strum(to_string = "color")]
    Color,
    #[serde(rename = "quote")]
    #[strum(to_string = "quote")]
    Quote,
    #[serde(rename = "card")]
    #[strum(to_string = "card")]
    Card,
    #[serde(rename = "grid")]
    #[strum(to_string = "grid")]
    Grid,
    #[serde(rename = "util-container")]
    #[strum(to_string = "util-container")]
    #[default]
    UtlityContainer,
    #[serde(rename = "image")]
    #[strum(to_string = "image")]
    Image,
    #[serde(rename = "hr-with-children")]
    #[strum(to_string = "hr-with-children")]
    HrWithChildren,
    #[serde(rename = "embeddable-hint-component")]
    #[strum(to_string = "embeddable-hint-component")]
    Hint,
    #[serde(rename = "emoji-component")]
    #[strum(to_string = "emoji-component")]
    Emoji,
    #[serde(rename = "tab-group")]
    #[strum(to_string = "tab-group")]
    Tabs,
    #[serde(rename = "tab-group-tab")]
    #[strum(to_string = "tab-group-tab")]
    Tab,
    #[serde(rename = "equation-reference")]
    #[strum(to_string = "equation-reference")]
    EqRef,
    #[serde(rename = "youtube")]
    #[strum(to_string = "youtube")]
    Youtube,
    #[serde(rename = "video")]
    #[strum(to_string = "video")]
    LocalVideo,
    #[serde(rename = "audio")]
    #[strum(to_string = "audio")]
    Audio,
    #[serde(rename = "model")]
    #[strum(to_string = "model")]
    Model,
    #[serde(rename = "paper")]
    #[strum(to_string = "paper")]
    Paper,
    #[serde(rename = "pdf")]
    #[strum(to_string = "pdf")]
    Pdf,
    #[serde(rename = "qr-code")]
    #[strum(to_string = "qr-code")]
    QrCode,
    #[serde(rename = "network")]
    #[strum(to_string = "network")]
    Network,
    #[serde(rename = "kanban-board")]
    #[strum(to_string = "kanban-board")]
    KanbanBoard,
    #[serde(rename = "kanban-list")]
    #[strum(to_string = "kanban-list")]
    KanbanList,
    #[serde(rename = "kanban-card")]
    #[strum(to_string = "kanban-card")]
    KanbanCard,
    #[serde(rename = "logic")]
    #[strum(to_string = "logic")]
    Logic,
    #[serde(rename = "table")]
    #[strum(to_string = "table")]
    Table,
    #[serde(rename = "template")]
    #[strum(to_string = "template")]
    Template,
    #[serde(rename = "figure-reference")]
    #[strum(to_string = "figure-reference")]
    FigRef,
    #[serde(rename = "line-plot")]
    #[strum(to_string = "line-plot")]
    LinePlot,
    #[serde(rename = "scatter-plot")]
    #[strum(to_string = "scatter-plot")]
    ScatterPlot,
    #[serde(rename = "bar-chart")]
    #[strum(to_string = "bar-chart")]
    BarChart,
    #[serde(rename = "pie-chart")]
    #[strum(to_string = "pie-chart")]
    PieChart,
    #[serde(rename = "line-plot-3d")]
    #[strum(to_string = "line-plot-3d")]
    LinePlot3D,
    #[serde(rename = "scatter-plot-3d")]
    #[strum(to_string = "scatter-plot-3d")]
    ScatterPlot3D,
    #[serde(rename = "surface-plot")]
    #[strum(to_string = "surface-plot")]
    SurfacePlot,
    #[serde(rename = "vector-field-plot")]
    #[strum(to_string = "vector-field-plot")]
    VectorFieldPlot,
    #[serde(rename = "quiver-plot")]
    #[strum(to_string = "quiver-plot")]
    QuiverPlot,
    #[serde(rename = "volume-plot")]
    #[strum(to_string = "volume-plot")]
    VolumePlot,
    #[serde(rename = "distribution-plot")]
    #[strum(to_string = "distribution-plot")]
    DistributionPlot,
    #[serde(rename = "carpet-contour-plot")]
    #[strum(to_string = "carpet-contour-plot")]
    CarpetContourPlot,
    #[serde(rename = "polar-plot")]
    #[strum(to_string = "polar-plot")]
    PolarPlot,
    #[serde(rename = "cdrmx-presentation")]
    #[strum(to_string = "cdrmx-presentation")]
    CDRMXPresentation,
    #[serde(rename = "cdrmx-slide")]
    #[strum(to_string = "cdrmx-slide")]
    CDRMXSlide,
}

impl FromStr for EmbeddableComponentId {
    type Err = ConundrumErrorVariant;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        EmbeddableComponentId::iter()
            .find(|f| f.to_string() == s)
            .ok_or(ConundrumErrorVariant::InternalParserError(
                ConundrumError::from_msg_and_details(
                    "Conundrum tried to convert an invalid string to a component name.",
                    "This likely means that you tried to create a component that does not exist.",
                ),
            ))
    }
}

impl EmbeddableComponentId {
    /// Components whose children are taken as written instead of parsed as Conundrum, like the
    /// Rhai code in a `<Logic>` block, CSV in a `<Table>`. They get their children as a single `Text` element.
    pub fn takes_raw_children(&self) -> bool {
        matches!(
            self,
            EmbeddableComponentId::Logic | EmbeddableComponentId::Table
        )
    }

    // Must match the file in the embedded directory.
    pub fn to_embedded_file_name(self, format: &InContentDocumentationFormat) -> String {
        format!("{}-{}.mdx", self, format)
    }
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator;

    use crate::embedded::in_content_documentation_id::get_file_names_in_dir;

    use super::*;

    #[test]
    fn all_in_content_documentation_exists() {
        // Where `EmbeddedComponentDocs` embeds them from, written by conundrum_docgen.
        let p =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/embedded/component_pages");
        let file_names = get_file_names_in_dir(&p)
            .expect("Reads the component_pages directory without throwing an error.");
        for doc_format in InContentDocumentationFormat::iter() {
            for id in EmbeddableComponentId::iter() {
                let file_name_should_exist = id.to_embedded_file_name(&doc_format.clone());
                assert!(
                    file_names.iter().any(|x| x == &file_name_should_exist),
                    "The {} does not appear to exist.",
                    file_name_should_exist
                )
            }
        }

        // assert_eq!(result, 4);
    }
}
