use crate::lang::lib::ui::components::academic::kanban::{
    kanban_board_component::KanbanBoardComponent, kanban_card_component::KanbanCardComponent,
    kanban_list_component::KanbanListComponent,
};
use crate::lang::lib::ui::components::academic::network::network_component::NetworkComponent;
use crate::{
    lang::{
        lib::ui::components::{
            academic::{
                equation_reference::equation_reference_model::EquationReference,
                figure_reference::figure_reference_model::FigureReference,
                plotting::{
                    three_d::{
                        line_plot::line_plot_3d::LinePlot3d, scatter_plot::scatter_plot_3d::ScatterPlot3d,
                        surface_plot::surface_plot::SurfacePlot,
                    },
                    two_d::{
                        bar_chart::bar_chart::BarChart, line_plot::line_plot::LinePlot, pie_chart::pie_chart::PieChart,
                        scatter_plot::scatter_plot::ScatterPlot,
                    },
                },
            },
            attention::{
                admonition::admonition::Admonition, hint::hint::Hint, hl::hl::Highlight, quote::quote_model::Quote,
                ul::ul::Underline,
            },
            cdrmx::{cdrmx_presentation_component::CDRMXPresentationComponent, cdrmx_slide_component::CDRMXSlideComponent},
            computation::logic::logic_component::LogicComponent,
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
                image::image::Image,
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
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    parsers::{
        conundrum::hr_with_children::hr_with_children_model::HrWithChildrenResult,
        markdown::markdown_extensions::emoji::emoji_model::EmojiResult,
    },
};
use serde::Serialize;
use typeshare::typeshare;

#[typeshare]
#[derive(Debug, Serialize, serde::Deserialize, Clone)]
#[serde(tag = "tag", content = "content")]
pub enum ConundrumComponentType {
    // Layout
    Toc(TableOfContents),
    Container(UtilityContainer),
    Card(Card),
    Tabs(TabsGroup),
    Tab(Tab),
    Grid(ResponsiveGrid),
    Hr(HrWithChildrenResult),
    // Attention
    Admonition(Admonition),
    Hint(Hint),
    Ul(Underline),
    Hl(Highlight),
    Emoji(EmojiResult),
    Quote(Quote),
    // Academic
    EqRef(EquationReference),
    FigRef(FigureReference),
    // Nested Documentation
    EmojiDocsDemo(EmojiDocsDemo),
    IconDocsDemo(IconDocsDemo),
    // Media
    Image(Image),
    Color(ColorComponent),
    Youtube(YoutubeComponent),
    LocalVideo(LocalVideoComponent),
    Audio(AudioComponent),
    Model(ModelComponent),
    Paper(PaperComponent),
    Pdf(PdfComponent),
    QrCode(QrCodeComponent),
    Network(NetworkComponent),
    KanbanBoard(KanbanBoardComponent),
    KanbanList(KanbanListComponent),
    KanbanCard(KanbanCardComponent),
    // Computation
    Logic(LogicComponent),
    Table(TableComponent),
    // Plotting
    LinePlot(LinePlot),
    ScatterPlot(ScatterPlot),
    BarChart(BarChart),
    PieChart(PieChart),
    LinePlot3d(LinePlot3d),
    ScatterPlot3d(ScatterPlot3d),
    SurfacePlot(SurfacePlot),
    // Presentations
    CDRMXPresentation(CDRMXPresentationComponent),
    CDRMXSlide(CDRMXSlideComponent),
}

impl ConundrumComponentType {
    pub fn component_is_block_level(&self) -> bool {
        match self {
            ConundrumComponentType::Card(_) => true,
            ConundrumComponentType::Admonition(_) => true,
            ConundrumComponentType::Hint(_) => true,
            ConundrumComponentType::Ul(_) => false,
            ConundrumComponentType::Hl(_) => false,
            ConundrumComponentType::Container(c) => !c.sizable.inline.is_some_and(|x| x.0),
            ConundrumComponentType::Color(c) => !c.sizable.inline.is_some_and(|x| x.0),
            ConundrumComponentType::Quote(_) => true,
            ConundrumComponentType::Tabs(_) => true,
            ConundrumComponentType::Tab(_) => true,
            ConundrumComponentType::EqRef(_) => false,
            ConundrumComponentType::Grid(_) => true,
            ConundrumComponentType::Emoji(_) => false,
            ConundrumComponentType::Hr(_) => true,
            ConundrumComponentType::EmojiDocsDemo(_) => true,
            ConundrumComponentType::IconDocsDemo(_) => true,
            ConundrumComponentType::Toc(_) => true,
            ConundrumComponentType::Youtube(_) => true,
            ConundrumComponentType::LocalVideo(_) => true,
            ConundrumComponentType::Audio(_) => true,
            ConundrumComponentType::Model(_) => true,
            ConundrumComponentType::Network(n) => n.is_block_level(),
            ConundrumComponentType::KanbanBoard(k) => k.embed.is_block_level(),
            ConundrumComponentType::KanbanList(k) => k.embed.is_block_level(),
            ConundrumComponentType::KanbanCard(k) => k.embed.is_block_level(),
            ConundrumComponentType::Paper(p) => {
                !p.image.sizable.as_ref().is_some_and(|s| s.inline.is_some_and(|b| b.0))
            }
            ConundrumComponentType::Pdf(p) => {
                !p.image.sizable.as_ref().is_some_and(|s| s.inline.is_some_and(|b| b.0))
            }
            // Like an image, it can be in a line of text, and on its own it isn't in a paragraph.
            ConundrumComponentType::QrCode(_) => false,
            ConundrumComponentType::Logic(l) => l.is_block_level(),
            ConundrumComponentType::Table(_) => true,
            ConundrumComponentType::FigRef(_) => false,
            ConundrumComponentType::LinePlot(p) => p.is_block_level(),
            ConundrumComponentType::ScatterPlot(p) => p.is_block_level(),
            ConundrumComponentType::BarChart(p) => p.is_block_level(),
            ConundrumComponentType::PieChart(p) => p.is_block_level(),
            ConundrumComponentType::LinePlot3d(p) => p.is_block_level(),
            ConundrumComponentType::ScatterPlot3d(p) => p.is_block_level(),
            ConundrumComponentType::SurfacePlot(p) => p.is_block_level(),
            ConundrumComponentType::CDRMXPresentation(_) => true,
            ConundrumComponentType::CDRMXSlide(_) => true,
            ConundrumComponentType::Image(i) => {
                i.sizable.as_ref().cloned().is_some_and(|s| s.inline.is_some_and(|b| b.0))
            }
        }
    }
}

impl HtmlJsComponentResult for ConundrumComponentType {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ConundrumComponentType::Card(s) => s.to_html_js_component(res),
            ConundrumComponentType::Admonition(s) => s.to_html_js_component(res),
            ConundrumComponentType::Hint(s) => s.to_html_js_component(res),
            ConundrumComponentType::Ul(s) => s.to_html_js_component(res),
            ConundrumComponentType::Hl(s) => s.to_html_js_component(res),
            ConundrumComponentType::Container(s) => s.to_html_js_component(res),
            ConundrumComponentType::Tabs(s) => s.to_html_js_component(res),
            ConundrumComponentType::Quote(s) => s.to_html_js_component(res),
            // Tab doesn't need to be rendered to html as the Tabs component is rendering it's
            // children directly.
            ConundrumComponentType::Tab(_) => Ok(String::from("")),
            ConundrumComponentType::EqRef(s) => s.to_html_js_component(res),
            ConundrumComponentType::Grid(s) => s.to_html_js_component(res),
            ConundrumComponentType::Emoji(s) => s.to_html_js_component(res),
            ConundrumComponentType::Hr(s) => s.to_html_js_component(res),
            ConundrumComponentType::EmojiDocsDemo(s) => s.to_html_js_component(res),
            ConundrumComponentType::IconDocsDemo(s) => s.to_html_js_component(res),
            ConundrumComponentType::Toc(s) => s.to_html_js_component(res),
            ConundrumComponentType::Image(s) => s.to_html_js_component(res),
            ConundrumComponentType::Color(s) => s.to_html_js_component(res),
            ConundrumComponentType::Youtube(s) => s.to_html_js_component(res),
            ConundrumComponentType::LocalVideo(s) => s.to_html_js_component(res),
            ConundrumComponentType::Audio(s) => s.to_html_js_component(res),
            ConundrumComponentType::Model(s) => s.to_html_js_component(res),
            ConundrumComponentType::Paper(s) => s.to_html_js_component(res),
            ConundrumComponentType::Pdf(s) => s.to_html_js_component(res),
            ConundrumComponentType::QrCode(s) => s.to_html_js_component(res),
            ConundrumComponentType::Network(s) => s.to_html_js_component(res),
            ConundrumComponentType::KanbanBoard(s) => s.to_html_js_component(res),
            ConundrumComponentType::KanbanList(s) => s.to_html_js_component(res),
            ConundrumComponentType::KanbanCard(s) => s.to_html_js_component(res),
            ConundrumComponentType::Logic(s) => s.to_html_js_component(res),
            ConundrumComponentType::Table(s) => s.to_html_js_component(res),
            ConundrumComponentType::FigRef(s) => s.to_html_js_component(res),
            ConundrumComponentType::LinePlot(s) => s.to_html_js_component(res),
            ConundrumComponentType::ScatterPlot(s) => s.to_html_js_component(res),
            ConundrumComponentType::BarChart(s) => s.to_html_js_component(res),
            ConundrumComponentType::PieChart(s) => s.to_html_js_component(res),
            ConundrumComponentType::LinePlot3d(s) => s.to_html_js_component(res),
            ConundrumComponentType::ScatterPlot3d(s) => s.to_html_js_component(res),
            ConundrumComponentType::SurfacePlot(s) => s.to_html_js_component(res),
            ConundrumComponentType::CDRMXPresentation(s) => s.to_html_js_component(res),
            ConundrumComponentType::CDRMXSlide(s) => s.to_html_js_component(res),
        }
    }
}

impl PlainTextComponentResult for ConundrumComponentType {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ConundrumComponentType::Card(s) => s.to_plain_text(res),
            ConundrumComponentType::Admonition(s) => s.to_plain_text(res),
            ConundrumComponentType::Hint(s) => s.to_plain_text(res),
            ConundrumComponentType::Ul(s) => s.to_plain_text(res),
            ConundrumComponentType::Hl(s) => s.to_plain_text(res),
            ConundrumComponentType::Container(s) => s.to_plain_text(res),
            ConundrumComponentType::Tabs(s) => s.to_plain_text(res),
            ConundrumComponentType::Tab(s) => s.to_plain_text(res),
            ConundrumComponentType::Quote(s) => s.to_plain_text(res),
            ConundrumComponentType::EqRef(s) => s.to_plain_text(res),
            ConundrumComponentType::Grid(s) => s.to_plain_text(res),
            ConundrumComponentType::Emoji(s) => s.to_plain_text(res),
            ConundrumComponentType::Hr(s) => s.to_plain_text(res),
            ConundrumComponentType::EmojiDocsDemo(s) => s.to_plain_text(res),
            ConundrumComponentType::IconDocsDemo(s) => s.to_plain_text(res),
            ConundrumComponentType::Toc(s) => s.to_plain_text(res),
            ConundrumComponentType::Image(s) => s.to_plain_text(res),
            ConundrumComponentType::Color(s) => s.to_plain_text(res),
            ConundrumComponentType::Youtube(s) => s.to_plain_text(res),
            ConundrumComponentType::LocalVideo(s) => s.to_plain_text(res),
            ConundrumComponentType::Audio(s) => s.to_plain_text(res),
            ConundrumComponentType::Model(s) => s.to_plain_text(res),
            ConundrumComponentType::Paper(s) => s.to_plain_text(res),
            ConundrumComponentType::Pdf(s) => s.to_plain_text(res),
            ConundrumComponentType::QrCode(s) => s.to_plain_text(res),
            ConundrumComponentType::Network(s) => s.to_plain_text(res),
            ConundrumComponentType::KanbanBoard(s) => s.to_plain_text(res),
            ConundrumComponentType::KanbanList(s) => s.to_plain_text(res),
            ConundrumComponentType::KanbanCard(s) => s.to_plain_text(res),
            ConundrumComponentType::Logic(s) => s.to_plain_text(res),
            ConundrumComponentType::Table(s) => s.to_plain_text(res),
            ConundrumComponentType::FigRef(s) => s.to_plain_text(res),
            ConundrumComponentType::LinePlot(s) => s.to_plain_text(res),
            ConundrumComponentType::ScatterPlot(s) => s.to_plain_text(res),
            ConundrumComponentType::BarChart(s) => s.to_plain_text(res),
            ConundrumComponentType::PieChart(s) => s.to_plain_text(res),
            ConundrumComponentType::LinePlot3d(s) => s.to_plain_text(res),
            ConundrumComponentType::ScatterPlot3d(s) => s.to_plain_text(res),
            ConundrumComponentType::SurfacePlot(s) => s.to_plain_text(res),
            ConundrumComponentType::CDRMXPresentation(s) => s.to_plain_text(res),
            ConundrumComponentType::CDRMXSlide(s) => s.to_plain_text(res),
        }
    }
}

impl MarkdownComponentResult for ConundrumComponentType {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ConundrumComponentType::Card(s) => s.to_markdown(res),
            ConundrumComponentType::Admonition(s) => s.to_markdown(res),
            ConundrumComponentType::Hint(s) => s.to_markdown(res),
            ConundrumComponentType::Ul(s) => s.to_markdown(res),
            ConundrumComponentType::Hl(s) => s.to_markdown(res),
            ConundrumComponentType::Container(s) => s.to_markdown(res),
            ConundrumComponentType::Tabs(s) => s.to_markdown(res),
            ConundrumComponentType::Tab(s) => s.to_markdown(res),
            ConundrumComponentType::EqRef(s) => s.to_markdown(res),
            ConundrumComponentType::Quote(s) => s.to_markdown(res),
            ConundrumComponentType::Grid(s) => s.to_markdown(res),
            ConundrumComponentType::Emoji(s) => s.to_markdown(res),
            ConundrumComponentType::Hr(s) => s.to_markdown(res),
            ConundrumComponentType::EmojiDocsDemo(s) => s.to_markdown(res),
            ConundrumComponentType::IconDocsDemo(s) => s.to_markdown(res),
            ConundrumComponentType::Toc(s) => s.to_markdown(res),
            ConundrumComponentType::Image(s) => s.to_markdown(res),
            ConundrumComponentType::Color(s) => s.to_markdown(res),
            ConundrumComponentType::Youtube(s) => s.to_markdown(res),
            ConundrumComponentType::LocalVideo(s) => s.to_markdown(res),
            ConundrumComponentType::Audio(s) => s.to_markdown(res),
            ConundrumComponentType::Model(s) => s.to_markdown(res),
            ConundrumComponentType::Paper(s) => s.to_markdown(res),
            ConundrumComponentType::Pdf(s) => s.to_markdown(res),
            ConundrumComponentType::QrCode(s) => s.to_markdown(res),
            ConundrumComponentType::Network(s) => s.to_markdown(res),
            ConundrumComponentType::KanbanBoard(s) => s.to_markdown(res),
            ConundrumComponentType::KanbanList(s) => s.to_markdown(res),
            ConundrumComponentType::KanbanCard(s) => s.to_markdown(res),
            ConundrumComponentType::Logic(s) => s.to_markdown(res),
            ConundrumComponentType::Table(s) => s.to_markdown(res),
            ConundrumComponentType::FigRef(s) => s.to_markdown(res),
            ConundrumComponentType::LinePlot(s) => s.to_markdown(res),
            ConundrumComponentType::ScatterPlot(s) => s.to_markdown(res),
            ConundrumComponentType::BarChart(s) => s.to_markdown(res),
            ConundrumComponentType::PieChart(s) => s.to_markdown(res),
            ConundrumComponentType::LinePlot3d(s) => s.to_markdown(res),
            ConundrumComponentType::ScatterPlot3d(s) => s.to_markdown(res),
            ConundrumComponentType::SurfacePlot(s) => s.to_markdown(res),
            ConundrumComponentType::CDRMXPresentation(s) => s.to_markdown(res),
            ConundrumComponentType::CDRMXSlide(s) => s.to_markdown(res),
        }
    }
}

impl ConundrumComponentResult for ConundrumComponentType {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ConundrumComponentType::Card(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Admonition(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Hint(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Ul(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Hl(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Container(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Tabs(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Tab(s) => s.to_conundrum_component(res),
            ConundrumComponentType::EqRef(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Grid(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Quote(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Emoji(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Hr(s) => s.to_conundrum_component(res),
            ConundrumComponentType::EmojiDocsDemo(s) => s.to_conundrum_component(res),
            ConundrumComponentType::IconDocsDemo(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Toc(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Image(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Color(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Youtube(s) => s.to_conundrum_component(res),
            ConundrumComponentType::LocalVideo(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Audio(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Model(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Paper(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Pdf(s) => s.to_conundrum_component(res),
            ConundrumComponentType::QrCode(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Network(s) => s.to_conundrum_component(res),
            ConundrumComponentType::KanbanBoard(s) => s.to_conundrum_component(res),
            ConundrumComponentType::KanbanList(s) => s.to_conundrum_component(res),
            ConundrumComponentType::KanbanCard(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Logic(s) => s.to_conundrum_component(res),
            ConundrumComponentType::Table(s) => s.to_conundrum_component(res),
            ConundrumComponentType::FigRef(s) => s.to_conundrum_component(res),
            ConundrumComponentType::LinePlot(s) => s.to_conundrum_component(res),
            ConundrumComponentType::ScatterPlot(s) => s.to_conundrum_component(res),
            ConundrumComponentType::BarChart(s) => s.to_conundrum_component(res),
            ConundrumComponentType::PieChart(s) => s.to_conundrum_component(res),
            ConundrumComponentType::LinePlot3d(s) => s.to_conundrum_component(res),
            ConundrumComponentType::ScatterPlot3d(s) => s.to_conundrum_component(res),
            ConundrumComponentType::SurfacePlot(s) => s.to_conundrum_component(res),
            ConundrumComponentType::CDRMXPresentation(s) => s.to_conundrum_component(res),
            ConundrumComponentType::CDRMXSlide(s) => s.to_conundrum_component(res),
        }
    }
}
