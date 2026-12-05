use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    media::video::local_video::local_video_component::LocalVideoComponent,
};

/// The in-content documentation for the `Video` component, kept next to every other embedded
/// component doc so that `Video?` and `Video??` show exactly the same text the AI tooling sees.
const VIDEO_DOCS_FULL: &str = include_str!("../../../../../../../embedded/component_docs/video-full.mdx");
const VIDEO_DOCS_SHORT: &str = include_str!("../../../../../../../embedded/component_docs/video-short.mdx");

/// ## Video config
///
/// The [`ComponentConfig`] for [`LocalVideoComponent`] (the `Video` component): its registry key,
/// kind and documentation.
pub fn video_component_config() -> ComponentConfig {
    ComponentConfig { name: LocalVideoComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: VIDEO_DOCS_FULL.to_string(),
                                            short: VIDEO_DOCS_SHORT.to_string() } }
}
