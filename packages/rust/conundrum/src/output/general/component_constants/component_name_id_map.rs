use std::collections::HashMap;

use lazy_static::lazy_static;

use crate::output::general::component_constants::{
    component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
};

lazy_static! {
    pub static ref COMPONENT_NAME_ID_MAP: HashMap<EmbeddableComponentName, EmbeddableComponentId> = {
        let mut map = HashMap::new();
        map.insert(EmbeddableComponentName::Card, EmbeddableComponentId::Card);
        map.insert(EmbeddableComponentName::Grid, EmbeddableComponentId::Grid);
        map.insert(EmbeddableComponentName::Ul, EmbeddableComponentId::Ul);
        // map.insert(EmbeddableComponentName::AINoteSummary, EmbeddableComponentId::AINoteSummary);
        map.insert(EmbeddableComponentName::Underline, EmbeddableComponentId::Ul);
        map.insert(EmbeddableComponentName::Hl, EmbeddableComponentId::Hl);
        map.insert(EmbeddableComponentName::Hint, EmbeddableComponentId::Hint);
        map.insert(EmbeddableComponentName::Highlight, EmbeddableComponentId::Hl);
        map.insert(EmbeddableComponentName::Admonition, EmbeddableComponentId::Admonition);
        map.insert(EmbeddableComponentName::HrWithChildren, EmbeddableComponentId::HrWithChildren);
        map.insert(EmbeddableComponentName::UtlityContainer, EmbeddableComponentId::UtlityContainer);
        map.insert(EmbeddableComponentName::Tabs, EmbeddableComponentId::Tabs);
        map.insert(EmbeddableComponentName::Tab, EmbeddableComponentId::Tab);
        map.insert(EmbeddableComponentName::EqRef, EmbeddableComponentId::EqRef);
        map.insert(EmbeddableComponentName::Toc, EmbeddableComponentId::Toc);
        map.insert(EmbeddableComponentName::Emoji, EmbeddableComponentId::Emoji);
        map.insert(EmbeddableComponentName::Quote, EmbeddableComponentId::Quote);
        map.insert(EmbeddableComponentName::Image, EmbeddableComponentId::Image);
        map.insert(EmbeddableComponentName::Color, EmbeddableComponentId::Color);
        map.insert(EmbeddableComponentName::Youtube, EmbeddableComponentId::Youtube);
        map.insert(EmbeddableComponentName::LocalVideo, EmbeddableComponentId::LocalVideo);
        map.insert(EmbeddableComponentName::Audio, EmbeddableComponentId::Audio);
        map.insert(EmbeddableComponentName::Model, EmbeddableComponentId::Model);
        map.insert(EmbeddableComponentName::Paper, EmbeddableComponentId::Paper);
        map.insert(EmbeddableComponentName::Pdf, EmbeddableComponentId::Pdf);
        map.insert(EmbeddableComponentName::QrCode, EmbeddableComponentId::QrCode);
        map.insert(EmbeddableComponentName::Network, EmbeddableComponentId::Network);
        map.insert(EmbeddableComponentName::KanbanBoard, EmbeddableComponentId::KanbanBoard);
        map.insert(EmbeddableComponentName::KanbanList, EmbeddableComponentId::KanbanList);
        map.insert(EmbeddableComponentName::KanbanCard, EmbeddableComponentId::KanbanCard);
        map.insert(EmbeddableComponentName::Logic, EmbeddableComponentId::Logic);
        map.insert(EmbeddableComponentName::Table, EmbeddableComponentId::Table);
        map.insert(EmbeddableComponentName::Template, EmbeddableComponentId::Template);
        map.insert(EmbeddableComponentName::Plot, EmbeddableComponentId::LinePlot);
        map.insert(EmbeddableComponentName::FigRef, EmbeddableComponentId::FigRef);
        map.insert(EmbeddableComponentName::LinePlot, EmbeddableComponentId::LinePlot);
        map.insert(EmbeddableComponentName::ScatterPlot, EmbeddableComponentId::ScatterPlot);
        map.insert(EmbeddableComponentName::BarChart, EmbeddableComponentId::BarChart);
        map.insert(EmbeddableComponentName::PieChart, EmbeddableComponentId::PieChart);
        map.insert(EmbeddableComponentName::LinePlot3D, EmbeddableComponentId::LinePlot3D);
        map.insert(EmbeddableComponentName::ScatterPlot3D, EmbeddableComponentId::ScatterPlot3D);
        map.insert(EmbeddableComponentName::SurfacePlot, EmbeddableComponentId::SurfacePlot);
        map.insert(EmbeddableComponentName::VectorFieldPlot, EmbeddableComponentId::VectorFieldPlot);
        map.insert(EmbeddableComponentName::QuiverPlot, EmbeddableComponentId::QuiverPlot);
        map.insert(EmbeddableComponentName::VolumePlot, EmbeddableComponentId::VolumePlot);
        map.insert(EmbeddableComponentName::DistributionPlot, EmbeddableComponentId::DistributionPlot);
        map.insert(EmbeddableComponentName::CarpetContourPlot, EmbeddableComponentId::CarpetContourPlot);
        map.insert(EmbeddableComponentName::PolarPlot, EmbeddableComponentId::PolarPlot);
        map.insert(EmbeddableComponentName::CDRMXPresentation, EmbeddableComponentId::CDRMXPresentation);
        map.insert(EmbeddableComponentName::CDRMXSlide, EmbeddableComponentId::CDRMXSlide);
        map
    };
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator;

    use super::*;

    #[test]
    fn component_name_id_map_is_exhaustive() {
        for component_name in EmbeddableComponentName::iter() {
            let value = COMPONENT_NAME_ID_MAP.get(&component_name);
            assert!(value.is_some(),
                    "The {} component could not be found in the COMPONENT_NAME_ID_MAP map.",
                    component_name);
        }
    }
}
