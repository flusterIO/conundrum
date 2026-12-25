use std::{cell::RefCell, sync::Arc};

use crate::lang::lib::ui::components::academic::kanban::{
    kanban_board_component::KanbanBoardComponent, kanban_card_component::KanbanCardComponent,
    kanban_list_component::KanbanListComponent,
};
use crate::lang::lib::ui::components::academic::network::network_component::NetworkComponent;
use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            academic::{
                equation_reference::equation_reference_model::EquationReference,
                figure_reference::figure_reference_model::FigureReference,
                plotting::{
                    three_d::{
                        line_plot::line_plot_3d::LinePlot3d, scatter_plot::scatter_plot_3d::ScatterPlot3d,
                        surface_plot::surface_plot::SurfacePlot,
                        vector_field_plot::vector_field_plot::VectorFieldPlot,
                        volume_plot::volume_plot::VolumePlot,
                    },
                    two_d::{
                        bar_chart::bar_chart::BarChart, line_plot::line_plot::LinePlot, pie_chart::pie_chart::PieChart,
                        scatter_plot::scatter_plot::ScatterPlot,
                        quiver_plot::quiver_plot::QuiverPlot,
                        distribution_plot::distribution_plot::DistributionPlot,
                        carpet_contour_plot::carpet_contour_plot::CarpetContourPlot,
                        polar_plot::polar_plot::PolarPlot,
                    },
                },
            },
            attention::{
                admonition::admonition::Admonition, hint::hint::Hint, hl::hl::Highlight, quote::quote_model::Quote,
                ul::ul::Underline,
            },
            cdrmx::{cdrmx_presentation_component::CDRMXPresentationComponent, cdrmx_slide_component::CDRMXSlideComponent},
            component_trait::ConundrumComponent,
            computation::logic::logic_component::LogicComponent,
            computation::template::template_component::TemplateComponent,
            layout::table::table_component::TableComponent,
            documentation::{emoji::emoji_docs_demo::EmojiDocsDemo, icon::icon_docs_demo::IconDocsDemo},
            layout::{
                card::card::Card,
                container::container_model::UtilityContainer,
                grid::grid::ResponsiveGrid,
                tabs::{tabs_group::TabsGroup, tabs_group_tab::Tab},
                toc::table_of_contents::TableOfContents,
            },
            media::{
                color::color_component_model::ColorComponent,
                image::image_carousel::image_or_carousel_from_props,
                audio::audio_component::AudioComponent,
                model3d::model_component::ModelComponent,
                paper::paper_component::PaperComponent,
                pdf::pdf_component::PdfComponent,
                qr_code::qr_code_component::QrCodeComponent,
                video::{
                    local_video::local_video_component::LocalVideoComponent,
                    youtube::youtube_component::YoutubeComponent,
                },
            },
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::conundrum_input::ArcState,
        },
    },
    output::general::component_constants::{
        any_component_id::AnyComponentName, component_ids::EmbeddableComponentId,
        documentation_component_name::DocumentationComponentName,
    },
    parsers::{
        conundrum::{
            hr_with_children::hr_with_children_model::HrWithChildrenResult, logic::object::object::ConundrumObject,
        },
        markdown::markdown_extensions::emoji::emoji_model::EmojiResult,
        react::conundrum_component::ConundrumComponentType,
    },
};
use dashmap::DashMap;
use lazy_static::lazy_static;
use winnow::error::ErrMode;

pub type ComponentGetter =
    Box<dyn Fn(ConundrumObject, Option<Vec<ParsedElement>>, ArcState) -> ConundrumModalResult<ConundrumComponentType>
            + Send
            + Sync>;

pub type ComponentMap = DashMap<String, ComponentGetter>;

lazy_static! {
    pub static ref COMPONENT_MAP: ComponentMap = {
        let m: ComponentMap = DashMap::new();
        m.insert(EmbeddableComponentId::Card.to_string(),
                 Box::new(|props, children, state| {
                     Card::from_props(props, children, state).map(ConundrumComponentType::Card)
                 }));
        m.insert(EmbeddableComponentId::Admonition.to_string(),
                 Box::new(|props, children, state| {
                     Admonition::from_props(props, children, state).map(ConundrumComponentType::Admonition)
                 }));
        m.insert(EmbeddableComponentId::Hint.to_string(),
                 Box::new(|props, children, state| {
                     Hint::from_props(props, children, state).map(ConundrumComponentType::Hint)
                 }));
        m.insert(EmbeddableComponentId::Ul.to_string(),
                 Box::new(|props, children, state| {
                     Underline::from_props(props, children, state).map(ConundrumComponentType::Ul)
                 }));
        m.insert(EmbeddableComponentId::Hl.to_string(),
                 Box::new(|props, children, state| {
                     Highlight::from_props(props, children, state).map(ConundrumComponentType::Hl)
                 }));
        m.insert(EmbeddableComponentId::Tab.to_string(),
                 Box::new(|props, children, state| {
                     Tab::from_props(props, children, state).map(ConundrumComponentType::Tab)
                 }));
        m.insert(EmbeddableComponentId::Tabs.to_string(),
                 Box::new(|props, children, state| {
                     TabsGroup::from_props(props, children, state).map(ConundrumComponentType::Tabs)
                 }));
        m.insert(EmbeddableComponentId::EqRef.to_string(),
                 Box::new(|props, children, state| {
                     EquationReference::from_props(props, children, state).map(ConundrumComponentType::EqRef)
                 }));
        m.insert(EmbeddableComponentId::HrWithChildren.to_string(),
                 Box::new(|props, children, state| {
                     HrWithChildrenResult::from_props(props, children, state).map(ConundrumComponentType::Hr)
                 }));
        m.insert(EmbeddableComponentId::UtlityContainer.to_string(),
                 Box::new(|props, children, state| {
                     UtilityContainer::from_props(props, children, state).map(ConundrumComponentType::Container)
                 }));
        m.insert(EmbeddableComponentId::Grid.to_string(),
                 Box::new(|props, children, state| {
                     ResponsiveGrid::from_props(props, children, state).map(ConundrumComponentType::Grid)
                 }));
        m.insert(EmbeddableComponentId::Emoji.to_string(),
                 Box::new(|props, children, state| {
                     EmojiResult::from_props(props, children, state).map(ConundrumComponentType::Emoji)
                 }));
        m.insert(DocumentationComponentName::EmojiDocumentationDemo.to_string(),
                 Box::new(|props, children, state| {
                     EmojiDocsDemo::from_props(props, children, state).map(ConundrumComponentType::EmojiDocsDemo)
                 }));
        m.insert(DocumentationComponentName::IconDocumentationDemo.to_string(),
                 Box::new(|props, children, state| {
                     IconDocsDemo::from_props(props, children, state).map(ConundrumComponentType::IconDocsDemo)
                 }));
        m.insert(EmbeddableComponentId::Toc.to_string(),
                 Box::new(|props, children, state| {
                     TableOfContents::from_props(props, children, state).map(ConundrumComponentType::Toc)
                 }));

        m.insert(EmbeddableComponentId::Quote.to_string(),
                 Box::new(|props, children, state| {
                     Quote::from_props(props, children, state).map(ConundrumComponentType::Quote)
                 }));
        m.insert(EmbeddableComponentId::Image.to_string(),
                 Box::new(image_or_carousel_from_props));
        m.insert(EmbeddableComponentId::Color.to_string(),
                 Box::new(|props, children, state| {
                     ColorComponent::from_props(props, children, state).map(ConundrumComponentType::Color)
                 }));
        m.insert(EmbeddableComponentId::Youtube.to_string(),
                 Box::new(|props, children, state| {
                     YoutubeComponent::from_props(props, children, state).map(ConundrumComponentType::Youtube)
                 }));
        m.insert(EmbeddableComponentId::LocalVideo.to_string(),
                 Box::new(|props, children, state| {
                     LocalVideoComponent::from_props(props, children, state).map(ConundrumComponentType::LocalVideo)
                 }));
        m.insert(EmbeddableComponentId::Audio.to_string(),
                 Box::new(|props, children, state| {
                     AudioComponent::from_props(props, children, state).map(ConundrumComponentType::Audio)
                 }));
        m.insert(EmbeddableComponentId::Model.to_string(),
                 Box::new(|props, children, state| {
                     ModelComponent::from_props(props, children, state).map(ConundrumComponentType::Model)
                 }));
        m.insert(EmbeddableComponentId::Paper.to_string(),
                 Box::new(|props, children, state| {
                     PaperComponent::from_props(props, children, state).map(ConundrumComponentType::Paper)
                 }));
        m.insert(EmbeddableComponentId::Pdf.to_string(),
                 Box::new(|props, children, state| {
                     PdfComponent::from_props(props, children, state).map(ConundrumComponentType::Pdf)
                 }));
        m.insert(EmbeddableComponentId::QrCode.to_string(),
                 Box::new(|props, children, state| {
                     QrCodeComponent::from_props(props, children, state).map(ConundrumComponentType::QrCode)
                 }));
        m.insert(EmbeddableComponentId::Network.to_string(),
                 Box::new(|props, children, state| {
                     NetworkComponent::from_props(props, children, state).map(ConundrumComponentType::Network)
                 }));
        m.insert(EmbeddableComponentId::KanbanBoard.to_string(),
                 Box::new(|props, children, state| {
                     KanbanBoardComponent::from_props(props, children, state).map(ConundrumComponentType::KanbanBoard)
                 }));
        m.insert(EmbeddableComponentId::KanbanList.to_string(),
                 Box::new(|props, children, state| {
                     KanbanListComponent::from_props(props, children, state).map(ConundrumComponentType::KanbanList)
                 }));
        m.insert(EmbeddableComponentId::KanbanCard.to_string(),
                 Box::new(|props, children, state| {
                     KanbanCardComponent::from_props(props, children, state).map(ConundrumComponentType::KanbanCard)
                 }));
        m.insert(EmbeddableComponentId::Template.to_string(),
                 Box::new(|props, children, state| {
                     TemplateComponent::from_props(props, children, state).map(ConundrumComponentType::Template)
                 }));
        m.insert(EmbeddableComponentId::Table.to_string(),
                 Box::new(|props, children, state| {
                     TableComponent::from_props(props, children, state).map(ConundrumComponentType::Table)
                 }));
        m.insert(EmbeddableComponentId::Logic.to_string(),
                 Box::new(|props, children, state| {
                     LogicComponent::from_props(props, children, state).map(ConundrumComponentType::Logic)
                 }));
        m.insert(EmbeddableComponentId::FigRef.to_string(),
                 Box::new(|props, children, state| {
                     FigureReference::from_props(props, children, state).map(ConundrumComponentType::FigRef)
                 }));
        m.insert(EmbeddableComponentId::LinePlot.to_string(),
                 Box::new(|props, children, state| {
                     LinePlot::from_props(props, children, state).map(ConundrumComponentType::LinePlot)
                 }));
        m.insert(EmbeddableComponentId::ScatterPlot.to_string(),
                 Box::new(|props, children, state| {
                     ScatterPlot::from_props(props, children, state).map(ConundrumComponentType::ScatterPlot)
                 }));
        m.insert(EmbeddableComponentId::BarChart.to_string(),
                 Box::new(|props, children, state| {
                     BarChart::from_props(props, children, state).map(ConundrumComponentType::BarChart)
                 }));
        m.insert(EmbeddableComponentId::PieChart.to_string(),
                 Box::new(|props, children, state| {
                     PieChart::from_props(props, children, state).map(ConundrumComponentType::PieChart)
                 }));
        m.insert(EmbeddableComponentId::LinePlot3D.to_string(),
                 Box::new(|props, children, state| {
                     LinePlot3d::from_props(props, children, state).map(ConundrumComponentType::LinePlot3d)
                 }));
        m.insert(EmbeddableComponentId::ScatterPlot3D.to_string(),
                 Box::new(|props, children, state| {
                     ScatterPlot3d::from_props(props, children, state).map(ConundrumComponentType::ScatterPlot3d)
                 }));
        m.insert(EmbeddableComponentId::SurfacePlot.to_string(),
                 Box::new(|props, children, state| {
                     SurfacePlot::from_props(props, children, state).map(ConundrumComponentType::SurfacePlot)
                 }));
        m.insert(EmbeddableComponentId::VectorFieldPlot.to_string(),
                 Box::new(|props, children, state| {
                     VectorFieldPlot::from_props(props, children, state).map(ConundrumComponentType::VectorFieldPlot)
                 }));
        m.insert(EmbeddableComponentId::QuiverPlot.to_string(),
                 Box::new(|props, children, state| {
                     QuiverPlot::from_props(props, children, state).map(ConundrumComponentType::QuiverPlot)
                 }));
        m.insert(EmbeddableComponentId::VolumePlot.to_string(),
                 Box::new(|props, children, state| {
                     VolumePlot::from_props(props, children, state).map(ConundrumComponentType::VolumePlot)
                 }));
        m.insert(EmbeddableComponentId::DistributionPlot.to_string(),
                 Box::new(|props, children, state| {
                     DistributionPlot::from_props(props, children, state).map(ConundrumComponentType::DistributionPlot)
                 }));
        m.insert(EmbeddableComponentId::CarpetContourPlot.to_string(),
                 Box::new(|props, children, state| {
                     CarpetContourPlot::from_props(props, children, state).map(ConundrumComponentType::CarpetContourPlot)
                 }));
        m.insert(EmbeddableComponentId::PolarPlot.to_string(),
                 Box::new(|props, children, state| {
                     PolarPlot::from_props(props, children, state).map(ConundrumComponentType::PolarPlot)
                 }));
        m.insert(EmbeddableComponentId::CDRMXPresentation.to_string(),
                 Box::new(|props, children, state| {
                     CDRMXPresentationComponent::from_props(props, children, state).map(ConundrumComponentType::CDRMXPresentation)
                 }));
        m.insert(EmbeddableComponentId::CDRMXSlide.to_string(),
                 Box::new(|props, children, state| {
                     CDRMXSlideComponent::from_props(props, children, state).map(ConundrumComponentType::CDRMXSlide)
                 }));
        m
    };
}

impl COMPONENT_MAP {
    pub fn get_by_component_name(&self,
                                 id: &AnyComponentName,
                                 props: ConundrumObject,
                                 children: Option<Vec<ParsedElement>>,
                                 state: ArcState)
                                 -> ConundrumModalResult<ConundrumComponentType> {
        let component_name_string = match id {
            AnyComponentName::UserEmbedded(u) => u.to_component_id().to_string(),
            AnyComponentName::Docs(d) => d.to_string(),
            AnyComponentName::AutoInserted(a) => a.to_string(),
        };
        let res = self.get(&component_name_string);
        match res {
            Some(s) => {
                let f = s.value();
                let r = f(props, children, state)?;
                Ok(r)
            }
            None => {
                Err(ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details("Missing Component",
                                                                                                                 "The component key you provided could not be found."))))
            }
        }
    }
}
