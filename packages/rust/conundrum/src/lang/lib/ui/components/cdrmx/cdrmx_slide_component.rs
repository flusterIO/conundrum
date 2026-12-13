use std::sync::Arc;

use askama::Template;
use winnow::error::ErrMode;

use crate::{
    cdrmx::cdrmx_slide_options::CDRMXSlideOptions,
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                cdrmx::cdrmx_slide_template::CDRMXSlideHTMLTemplate,
                component_trait::ConundrumComponent,
            },
            ui_types::children::Children,
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::{
                conundrum_input::ArcState, conundrum_template::CDRMTemplatePossiblyRepresentable,
                fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult,
                markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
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

// AGENT-TO-DO: Implement the missing or incomplete traits marked with a "todo" macro. This component will need to render in all
// environments, despite the fact that it's primarily an interactive output. Use a boxed output in
// the CLI environment using the boxy_cli package.

impl MarkdownComponentResult for CDRMXSlideComponent {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        todo!()
    }
}

impl PlainTextComponentResult for CDRMXSlideComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        todo!()
    }
}

impl HtmlJsComponentResult for CDRMXSlideComponent {
    fn to_html_js_component(&self, state: ArcState) -> ConundrumModalResult<String> {
        let templ = self.to_cdrm_template(Arc::clone(&state))?;
        templ.render().map_err(|e| {
            log::error!(
                "Error rendering CDRMX Slide: {:?}\nSlide id: {:?}",
                e,
                self.id.clone()
            );
            winnow::error::ErrMode::Cut(ConundrumErrorVariant::GeneralRenderError {
                component_name: AnyComponentName::UserEmbedded(EmbeddableComponentName::CDRMXSlide),
                error_string: format!("{:?}", e),
            })
        })
    }
}

impl CDRMTemplatePossiblyRepresentable<CDRMXSlideHTMLTemplate> for CDRMXSlideComponent {
    fn to_cdrm_template(&self, state: ArcState) -> ConundrumModalResult<CDRMXSlideHTMLTemplate> {
        let s = state.read_arc();
        let idx: usize = match state.read_arc().cdrmx.as_ref().cloned() {
            Some(x) => x.index_of_slide_id(self.id.clone()),
            None => Err(ErrMode::Cut(ConundrumErrorVariant::CDRMXSlideNotFound(
                self.id.clone(),
            ))),
        }?;
        Ok(CDRMXSlideHTMLTemplate {
            id: self.id.clone(),
            options: self.options.clone(),
            children: self.children.render(Arc::clone(&state))?,
            slide_index: idx as u32,
        })
    }
}

impl ConundrumComponentResult for CDRMXSlideComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let s = res.read_arc();
        if s.is_plain_text() {
            drop(s);
            self.to_plain_text(Arc::clone(&res))
        } else if s.is_markdown_or_search_or_ai() {
            drop(s);
            self.to_markdown(Arc::clone(&res))
        } else {
            drop(s);
            self.to_html_js_component(Arc::clone(&res))
        }
    }
}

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
        let options = CDRMXSlideOptions::from(props.clone());
        Ok(CDRMXSlideComponent {
            id,
            options,
            children: c,
        })
    }
}
