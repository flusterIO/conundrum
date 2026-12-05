use crate::lang::lib::ui::components::{
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
    media::audio::audio_component::AudioComponent,
};

/// The in-content documentation for the `Audio` component, kept next to every other embedded
/// component doc so that `Audio?` and `Audio??` show exactly the same text the AI tooling sees.
const AUDIO_DOCS_FULL: &str = include_str!("../../../../../../embedded/component_docs/audio-full.mdx");
const AUDIO_DOCS_SHORT: &str = include_str!("../../../../../../embedded/component_docs/audio-short.mdx");

/// ## Audio config
///
/// The [`ComponentConfig`] for [`AudioComponent`]: its registry key, kind and documentation.
pub fn audio_component_config() -> ComponentConfig {
    ComponentConfig { name: AudioComponent::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: AUDIO_DOCS_FULL.to_string(),
                                            short: AUDIO_DOCS_SHORT.to_string() } }
}
