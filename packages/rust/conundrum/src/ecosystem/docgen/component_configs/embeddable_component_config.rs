use serde::{Deserialize, Serialize};

use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet, configs,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
};

/// The Rust equivalent of `EmbeddableComponentConfig` in TypeScript.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddableComponentConfig {
    /// Required since some components can be written under more than one name.
    pub id: EmbeddableComponentId,
    /// The names the component can be written as. The first is its primary name.
    pub names: Vec<EmbeddableComponentName>,
    /// Ranked in order of priority. The first may be used as a default.
    pub categories: Vec<ComponentCategory>,
    pub description: String,
    /// The component's long-form documentation source, relative to the Fluster
    /// repository root (carried over from TypeScript's `docsPath`). Deprecated
    /// and now completely useless.
    pub docs_path: String,
    /// True for components used inside a paragraph (like a highlight), false for
    /// block-level ones (like an admonition).
    pub is_inline: bool,
    /// How often the component occurs in generated test content, relative to an
    /// `Admonition` at 1.
    pub test_quantity_scalar: f32,
    pub snippets: Vec<ComponentSnippet>,
}

impl EmbeddableComponentConfig {
    /// The name the component is documented under.
    pub fn primary_name(&self) -> &EmbeddableComponentName {
        &self.names[0]
    }
}

/// Every embeddable component config, in the same order as TypeScript's
/// `embeddableComponentConfigs`.
pub fn embeddable_component_configs() -> Vec<EmbeddableComponentConfig> {
    vec![
        configs::admonition::config(),
        configs::hl::config(),
        configs::ul::config(),
        configs::card::config(),
        configs::container::config(),
        configs::grid::config(),
        configs::hr::config(),
        configs::hint::config(),
        configs::tab::config(),
        configs::tabs::config(),
        configs::eq_ref::config(),
        configs::fig_ref::config(),
        configs::emoji::config(),
        configs::toc::config(),
        configs::quote::config(),
        configs::image::config(),
        configs::color::config(),
        configs::youtube::config(),
        configs::video::config(),
        configs::audio::config(),
        configs::model::config(),
        configs::paper::config(),
        configs::pdf::config(),
        configs::qr_code::config(),
        configs::network::config(),
        configs::kanban::board_config(),
        configs::kanban::list_config(),
        configs::kanban::card_config(),
        configs::logic::config(),
        configs::table::config(),
        configs::template::config(),
        configs::line_plot::config(),
        configs::scatter_plot::config(),
        configs::bar_chart::config(),
        configs::pie_chart::config(),
        configs::line_plot_3d::config(),
        configs::scatter_plot_3d::config(),
        configs::surface_plot::config(),
        configs::vector_field_plot::config(),
        configs::quiver_plot::config(),
        configs::volume_plot::config(),
        configs::distribution_plot::config(),
        configs::carpet_contour_plot::config(),
        configs::polar_plot::config(),
        configs::cdrmx_presentation::config(),
        configs::cdrmx_slide::config(),
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_config_has_a_name_and_a_category() {
        for config in embeddable_component_configs() {
            assert!(!config.names.is_empty(), "{} has no names", config.id);
            assert!(
                !config.categories.is_empty(),
                "{} has no categories",
                config.id
            );
        }
    }

    #[test]
    fn names_belong_to_their_component() {
        for config in embeddable_component_configs() {
            for name in &config.names {
                assert_eq!(
                    name.to_component_id(),
                    config.id,
                    "{} is listed under {}",
                    name,
                    config.id
                );
            }
        }
    }

    #[test]
    fn ids_and_snippet_labels_are_unique() {
        let mut ids = HashSet::new();
        let mut labels = HashSet::new();
        for config in embeddable_component_configs() {
            assert!(ids.insert(config.id), "{} is configured twice", config.id);
            for snippet in config.snippets {
                assert!(
                    labels.insert(snippet.label.clone()),
                    "snippet label {} is used twice",
                    snippet.label
                );
            }
        }
    }
}
