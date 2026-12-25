use crate::lang::lib::ui::components::{
    academic::{
        figure_reference::figure_reference_config::figure_reference_component_config,
        plotting::{
            three_d::{
                line_plot::line_plot_3d_config::line_plot_3d_component_config,
                scatter_plot::scatter_plot_3d_config::scatter_plot_3d_component_config,
                surface_plot::surface_plot_config::surface_plot_component_config,
                vector_field_plot::vector_field_plot_config::vector_field_plot_component_config,
                volume_plot::volume_plot_config::volume_plot_component_config,
            },
            two_d::{
                bar_chart::bar_chart_config::bar_chart_component_config,
                line_plot::line_plot_config::line_plot_component_config,
                pie_chart::pie_chart_config::pie_chart_component_config,
                scatter_plot::scatter_plot_config::scatter_plot_component_config,
                quiver_plot::quiver_plot_config::quiver_plot_component_config,
                distribution_plot::distribution_plot_config::distribution_plot_component_config,
                carpet_contour_plot::carpet_contour_plot_config::carpet_contour_plot_component_config,
                polar_plot::polar_plot_config::polar_plot_component_config,
            },
        },
    },
    component_config::component_config::ComponentConfig,
    computation::logic::logic_config::logic_component_config,
    media::{
        audio::audio_config::audio_component_config, model3d::model_config::model_component_config,
        paper::paper_config::paper_component_config,
        pdf::pdf_config::pdf_component_config,
        qr_code::qr_code_config::qr_code_component_config,
        video::{local_video::video_config::video_component_config, youtube::youtube_config::youtube_component_config},
    },
};

pub fn get_all_component_configs() -> Vec<ComponentConfig> {
    let items: Vec<ComponentConfig> = vec![youtube_component_config(),
                                           video_component_config(),
                                           audio_component_config(),
                                           model_component_config(),
                                           paper_component_config(),
                                           pdf_component_config(),
                                           qr_code_component_config(),
                                           crate::lang::lib::ui::components::academic::network::network_config::network_component_config(),
                                           crate::lang::lib::ui::components::computation::template::template_config::template_component_config(),
                                           crate::lang::lib::ui::components::academic::kanban::kanban_config::kanban_board_component_config(),
                                           crate::lang::lib::ui::components::academic::kanban::kanban_config::kanban_list_component_config(),
                                           crate::lang::lib::ui::components::academic::kanban::kanban_config::kanban_card_component_config(),
                                           logic_component_config(),
                                           figure_reference_component_config(),
                                           line_plot_component_config(),
                                           scatter_plot_component_config(),
                                           bar_chart_component_config(),
                                           pie_chart_component_config(),
                                           line_plot_3d_component_config(),
                                           scatter_plot_3d_component_config(),
                                           surface_plot_component_config(),
                                           vector_field_plot_component_config(),
                                           quiver_plot_component_config(),
                                           volume_plot_component_config(),
                                           distribution_plot_component_config(),
                                           carpet_contour_plot_component_config(),
                                           polar_plot_component_config()];
    items
}
