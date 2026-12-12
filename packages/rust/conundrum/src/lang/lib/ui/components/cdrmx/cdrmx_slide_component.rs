use std::sync::Arc;

use crate::{
    cdrmx::cdrmx_slide_options::CDRMXSlideOptions,
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{components::component_trait::ConundrumComponent, ui_types::children::Children},
        runtime::{
            state::{
                conundrum_error::ConundrumError, conundrum_error_variant::ConundrumModalResult,
            },
            traits::conundrum_input::ArcState,
        },
    },
    output::{
        general::component_constants::{
            any_component_id::AnyComponentName, component_names::EmbeddableComponentName,
        },
        html::dom::dom_id::DOMId,
    },
    parsers::conundrum::logic::object::object::ConundrumObject,
};

#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct CDRMXSlideComponent {
    pub id: DOMId,
    #[serde(default = "Default::default")]
    pub options: CDRMXSlideOptions,
    #[serde(default = "Children::new_empty")]
    pub children: Children,
}

// AGENT-TO-DO: Implement the missing traits. This component will need to render in all
// environments, despit the fact that it's primarily an interactive output. Use a boxed output in
// the CLI ennvironment if possible to indicate the separation of slides. Use an **existing**
// library for the boxed output, don't re-invent the wheel.
//
// RESUME: Pick back up here and implement missing traits, half-assed until the agent can dedicate
// time to the tedious stuff.

impl ConundrumComponent for CDRMXSlideComponent {
    fn get_component_id()
    -> crate::output::general::component_constants::any_component_id::AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::CDRMXSlide)
    }

    fn from_props(
        props: ConundrumObject,
        children: Option<Vec<ParsedElement>>,
        state: ArcState,
    ) -> ConundrumModalResult<Self>
    where
        Self: Sized,
    {
        let raw = match children.as_deref() {
            Some([ParsedElement::Text(t)]) => t.clone(),
            _ => String::new(),
        };
        let c = match children {
            Some(s) => Children(s),
            None => {
                let _state = std::sync::Arc::clone(&state);
                _state
                    .write_arc()
                    .push_warning(ConundrumError::from_msg_and_details(
                        "Missing Children",
                        "Failed to find a required Children property for the CDRMXSlideComponent",
                    ));
                drop(_state);
                Children::new_empty()
            }
        };
        let mut id: DOMId;
        if let Ok(x) = props.get_string("id", None) {
            id = x.0.into();
        } else {
            let s = Arc::clone(&state);
            id = s.write_arc().dom.new_id();
        }
        Ok(CDRMXSlideComponent {
            id,
            options,
            children: c,
        })
    }
}
