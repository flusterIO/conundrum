use std::str::FromStr;

use fake::Dummy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;
use strum_macros::{Display, EnumIter};
use typeshare::typeshare;

use crate::{
    lang::runtime::state::{
        conundrum_error::ConundrumError, conundrum_error_variant::ConundrumErrorVariant,
    },
    output::general::component_constants::component_ids::EmbeddableComponentId,
};

#[typeshare]
#[derive(
    Display,
    Debug,
    Clone,
    EnumIter,
    Hash,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    Dummy,
    specta::Type,
)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum EmbeddableComponentName {
    #[serde(rename = "Toc")]
    #[strum(to_string = "Toc")]
    Toc,
    #[serde(rename = "Admonition")]
    #[strum(to_string = "Admonition")]
    Admonition,
    #[serde(rename = "Hl")]
    #[strum(to_string = "Hl")]
    Hl,
    #[serde(rename = "Highlight")]
    #[strum(to_string = "Highlight")]
    Highlight,
    #[serde(rename = "Ul")]
    #[strum(to_string = "Ul")]
    Ul,
    #[serde(rename = "Underline")]
    #[strum(to_string = "Underline")]
    Underline,
    #[serde(rename = "Color")]
    #[strum(to_string = "Color")]
    Color,
    #[serde(rename = "Card")]
    #[strum(to_string = "Card")]
    Card,
    #[serde(rename = "Grid")]
    #[strum(to_string = "Grid")]
    Grid,
    #[serde(rename = "Container")]
    #[strum(to_string = "Container")]
    UtlityContainer,
    #[serde(rename = "Hr")]
    #[strum(to_string = "Hr")]
    HrWithChildren,
    #[serde(rename = "Hint")]
    #[strum(to_string = "Hint")]
    Hint,
    #[serde(rename = "Quote")]
    #[strum(to_string = "Quote")]
    Quote,
    #[serde(rename = "Emoji")]
    #[strum(to_string = "Emoji")]
    Emoji,
    #[serde(rename = "EqRef")]
    #[strum(to_string = "EqRef")]
    EqRef,
    #[serde(rename = "Tabs")]
    #[strum(to_string = "Tabs")]
    Tabs,
    #[serde(rename = "Tab")]
    #[strum(to_string = "Tab")]
    Tab,
    #[serde(rename = "Image")]
    #[strum(to_string = "Image")]
    Image,
    // #[serde(rename = "AINoteSummary")]
    // #[strum(to_string = "AINoteSummary")]
    // AINoteSummary,
    #[serde(rename = "Youtube")]
    #[strum(to_string = "Youtube")]
    Youtube,
    #[serde(rename = "Video")]
    #[strum(to_string = "Video")]
    LocalVideo,
    #[serde(rename = "Audio")]
    #[strum(to_string = "Audio")]
    Audio,
    #[serde(rename = "Model")]
    #[strum(to_string = "Model")]
    Model,
    #[serde(rename = "Paper")]
    #[strum(to_string = "Paper")]
    Paper,
    #[serde(rename = "PDF")]
    #[strum(to_string = "PDF")]
    Pdf,
    #[serde(rename = "QRCode")]
    #[strum(to_string = "QRCode")]
    QrCode,
    #[serde(rename = "Network")]
    #[strum(to_string = "Network")]
    Network,
    #[serde(rename = "KanbanBoard")]
    #[strum(to_string = "KanbanBoard")]
    KanbanBoard,
    #[serde(rename = "KanbanList")]
    #[strum(to_string = "KanbanList")]
    KanbanList,
    #[serde(rename = "KanbanCard")]
    #[strum(to_string = "KanbanCard")]
    KanbanCard,
    #[serde(rename = "Logic")]
    #[strum(to_string = "Logic")]
    Logic,
    #[serde(rename = "Table")]
    #[strum(to_string = "Table")]
    Table,
    #[serde(rename = "Template")]
    #[strum(to_string = "Template")]
    Template,
    #[serde(rename = "Plot")]
    #[strum(to_string = "Plot")]
    /// The original name of `LinePlot`.
    Plot,
    #[serde(rename = "FigRef")]
    #[strum(to_string = "FigRef")]
    FigRef,
    #[serde(rename = "LinePlot")]
    #[strum(to_string = "LinePlot")]
    LinePlot,
    #[serde(rename = "ScatterPlot")]
    #[strum(to_string = "ScatterPlot")]
    ScatterPlot,
    #[serde(rename = "BarChart")]
    #[strum(to_string = "BarChart")]
    BarChart,
    #[serde(rename = "PieChart")]
    #[strum(to_string = "PieChart")]
    PieChart,
    #[serde(rename = "LinePlot3D")]
    #[strum(to_string = "LinePlot3D")]
    LinePlot3D,
    #[serde(rename = "ScatterPlot3D")]
    #[strum(to_string = "ScatterPlot3D")]
    ScatterPlot3D,
    #[serde(rename = "SurfacePlot")]
    #[strum(to_string = "SurfacePlot")]
    SurfacePlot,
    #[serde(rename = "VectorFieldPlot")]
    #[strum(to_string = "VectorFieldPlot")]
    VectorFieldPlot,
    #[serde(rename = "QuiverPlot")]
    #[strum(to_string = "QuiverPlot")]
    QuiverPlot,
    #[serde(rename = "VolumePlot")]
    #[strum(to_string = "VolumePlot")]
    VolumePlot,
    #[serde(rename = "DistributionPlot")]
    #[strum(to_string = "DistributionPlot")]
    DistributionPlot,
    #[serde(rename = "CarpetContourPlot")]
    #[strum(to_string = "CarpetContourPlot")]
    CarpetContourPlot,
    #[serde(rename = "PolarPlot")]
    #[strum(to_string = "PolarPlot")]
    PolarPlot,
    #[serde(rename = "CDRMXPresentation")]
    #[strum(to_string = "CDRMXPresentation")]
    CDRMXPresentation,
    #[serde(rename = "CDRMXSlide")]
    #[strum(to_string = "CDRMXSlide")]
    CDRMXSlide,
}

impl FromStr for EmbeddableComponentName {
    type Err = ConundrumErrorVariant;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        EmbeddableComponentName::iter().find(|item| {
            item.to_string().as_str() == s
        }).ok_or(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details("Invalid component name", "Conundrum found a component name that doesn't exist It looks like you might be using a valid syntax with a component name that's not available. See `Components??` for the documentation of the available components.")))
    }
}

impl EmbeddableComponentName {
    pub fn to_component_id(&self) -> EmbeddableComponentId {
        match self {
            EmbeddableComponentName::UtlityContainer => EmbeddableComponentId::UtlityContainer,
            EmbeddableComponentName::Hint => EmbeddableComponentId::Hint,
            EmbeddableComponentName::HrWithChildren => EmbeddableComponentId::HrWithChildren,
            EmbeddableComponentName::Grid => EmbeddableComponentId::Grid,
            EmbeddableComponentName::Underline => EmbeddableComponentId::Ul,
            EmbeddableComponentName::Ul => EmbeddableComponentId::Ul,
            EmbeddableComponentName::Hl => EmbeddableComponentId::Hl,
            EmbeddableComponentName::Highlight => EmbeddableComponentId::Hl,
            EmbeddableComponentName::Admonition => EmbeddableComponentId::Admonition,
            EmbeddableComponentName::Card => EmbeddableComponentId::Card,
            // EmbeddableComponentName::AINoteSummary => EmbeddableComponentId::AINoteSummary,
            EmbeddableComponentName::Tabs => EmbeddableComponentId::Tabs,
            EmbeddableComponentName::Tab => EmbeddableComponentId::Tab,
            EmbeddableComponentName::EqRef => EmbeddableComponentId::EqRef,
            EmbeddableComponentName::Emoji => EmbeddableComponentId::Emoji,
            EmbeddableComponentName::Toc => EmbeddableComponentId::Toc,
            EmbeddableComponentName::Image => EmbeddableComponentId::Image,
            EmbeddableComponentName::Quote => EmbeddableComponentId::Quote,
            EmbeddableComponentName::Color => EmbeddableComponentId::Color,
            EmbeddableComponentName::Youtube => EmbeddableComponentId::Youtube,
            EmbeddableComponentName::LocalVideo => EmbeddableComponentId::LocalVideo,
            EmbeddableComponentName::Audio => EmbeddableComponentId::Audio,
            EmbeddableComponentName::Model => EmbeddableComponentId::Model,
            EmbeddableComponentName::Paper => EmbeddableComponentId::Paper,
            EmbeddableComponentName::Pdf => EmbeddableComponentId::Pdf,
            EmbeddableComponentName::QrCode => EmbeddableComponentId::QrCode,
            EmbeddableComponentName::Network => EmbeddableComponentId::Network,
            EmbeddableComponentName::KanbanBoard => EmbeddableComponentId::KanbanBoard,
            EmbeddableComponentName::KanbanList => EmbeddableComponentId::KanbanList,
            EmbeddableComponentName::KanbanCard => EmbeddableComponentId::KanbanCard,
            EmbeddableComponentName::Logic => EmbeddableComponentId::Logic,
            EmbeddableComponentName::Table => EmbeddableComponentId::Table,
            EmbeddableComponentName::Template => EmbeddableComponentId::Template,
            EmbeddableComponentName::Plot => EmbeddableComponentId::LinePlot,
            EmbeddableComponentName::FigRef => EmbeddableComponentId::FigRef,
            EmbeddableComponentName::LinePlot => EmbeddableComponentId::LinePlot,
            EmbeddableComponentName::ScatterPlot => EmbeddableComponentId::ScatterPlot,
            EmbeddableComponentName::BarChart => EmbeddableComponentId::BarChart,
            EmbeddableComponentName::PieChart => EmbeddableComponentId::PieChart,
            EmbeddableComponentName::LinePlot3D => EmbeddableComponentId::LinePlot3D,
            EmbeddableComponentName::ScatterPlot3D => EmbeddableComponentId::ScatterPlot3D,
            EmbeddableComponentName::SurfacePlot => EmbeddableComponentId::SurfacePlot,
            EmbeddableComponentName::VectorFieldPlot => EmbeddableComponentId::VectorFieldPlot,
            EmbeddableComponentName::QuiverPlot => EmbeddableComponentId::QuiverPlot,
            EmbeddableComponentName::VolumePlot => EmbeddableComponentId::VolumePlot,
            EmbeddableComponentName::DistributionPlot => EmbeddableComponentId::DistributionPlot,
            EmbeddableComponentName::CarpetContourPlot => EmbeddableComponentId::CarpetContourPlot,
            EmbeddableComponentName::PolarPlot => EmbeddableComponentId::PolarPlot,
            EmbeddableComponentName::CDRMXPresentation => EmbeddableComponentId::CDRMXPresentation,
            EmbeddableComponentName::CDRMXSlide => EmbeddableComponentId::CDRMXSlide,
        }
    }
}
