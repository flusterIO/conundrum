use crate::lang::lib::ui::components::{
    component_config::component_config::ComponentConfig,
    computation::{logic::logic_config::logic_component_config, plot::plot_config::plot_component_config},
    media::video::youtube::youtube_config::youtube_component_config,
};

pub fn get_all_component_configs() -> Vec<ComponentConfig> {
    let items: Vec<ComponentConfig> = vec![youtube_component_config(), logic_component_config(), plot_component_config()];
    items
}
