use crate::{
    cdrmx::cdrmx_options::CDRMXOptions,
    lang::lib::ui::components::cdrmx::cdrmx_slide_component::CDRMXSlideComponent,
    output::html::dom::dom_id::DOMId, utils::serde_utils::SerdeDefaults,
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct CDRMXPresentationComponent {
    pub id: DOMId,
    #[serde(default = "Default::default")]
    pub options: CDRMXOptions,
    #[serde(default = "SerdeDefaults::default_empty_vec")]
    pub slides: Vec<CDRMXSlideComponent>,
}
