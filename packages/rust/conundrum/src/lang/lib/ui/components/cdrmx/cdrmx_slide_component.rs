use std::sync::Arc;

use askama::Template;

use crate::{
    cdrmx::cdrmx_slide_options::CDRMXSlideOptions,
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                cdrmx::{
                    cdrmx_presentation_component::CDRMXPresentationComponent,
                    cdrmx_slide_template::CDRMXSlideHTMLTemplate,
                },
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
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult,
                markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
                terminal_component_result::TerminalComponentResult,
            },
        },
    },
    output::{
        general::component_constants::{any_component_id::AnyComponentName, component_names::EmbeddableComponentName},
        html::dom::dom_id::DOMId,
        text::terminal_slide,
    },
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// One slide of a [`CDRMXPresentationComponent`].
///
/// ```jsx
/// <CDRMXPresentation>
///     <CDRMXSlide center>
///         # My talk
///     </CDRMXSlide>
///     <CDRMXSlide>
///         ## The first point
///     </CDRMXSlide>
/// </CDRMXPresentation>
/// ```
///
/// A slide on its own, outside a presentation, is shown as a presentation of one slide.
#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct CDRMXSlideComponent {
    pub id: DOMId,
    #[serde(default = "Default::default")]
    pub options: CDRMXSlideOptions,
    #[serde(default = "Children::new_empty")]
    pub children: Children,
}

impl CDRMXSlideComponent {
    /// A slide with the default options, for a presentation written without slide tags.
    pub fn implicit(children: Vec<ParsedElement>, state: &ArcState) -> Self {
        let id = state.write_arc().dom.new_id();
        CDRMXSlideComponent { id,
                              options: CDRMXSlideOptions::default(),
                              children: Children(children) }
    }

    /// The slide as HTML, at `slide_index` in its presentation.
    pub fn render_html(&self, slide_index: usize, state: ArcState) -> ConundrumModalResult<String> {
        let templ = CDRMXSlideHTMLTemplate { id: self.id.clone(),
                                             attributes: self.options.html_attributes(),
                                             children: self.children.render(Arc::clone(&state))?,
                                             slide_index: slide_index as u32 };
        templ.render().map_err(|e| {
                          log::error!("Error rendering CDRMX Slide: {:?}\nSlide id: {:?}", e, self.id);
                          winnow::error::ErrMode::Cut(ConundrumErrorVariant::GeneralRenderError {
                              component_name: AnyComponentName::UserEmbedded(EmbeddableComponentName::CDRMXSlide),
                              error_string: format!("{:?}", e),
                          })
                      })
    }

    /// The slide for the terminal, in a box headed with its place in the presentation.
    pub fn render_terminal(&self, slide_index: usize, slide_count: usize, state: ArcState)
                           -> ConundrumModalResult<String> {
        let body = self.children.render(Arc::clone(&state))?;
        let width = terminal_slide::slide_width(state.read_arc().terminal_width);
        let header = format!("Slide {} of {}", slide_index + 1, slide_count);
        Ok(terminal_slide::boxed_slide(&header, &body, width))
    }
}

impl MarkdownComponentResult for CDRMXSlideComponent {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(self.children.render(res)?.trim_matches('\n').to_string())
    }
}

impl PlainTextComponentResult for CDRMXSlideComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(self.children.render(res)?.trim_matches('\n').to_string())
    }
}

impl TerminalComponentResult for CDRMXSlideComponent {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.render_terminal(0, 1, res)
    }
}

impl HtmlJsComponentResult for CDRMXSlideComponent {
    /// A slide outside a presentation: a presentation of this one slide.
    fn to_html_js_component(&self, state: ArcState) -> ConundrumModalResult<String> {
        CDRMXPresentationComponent::of_slides(vec![self.clone()], &state).render_html(false, state)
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
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::CDRMXSlide)
    }

    fn from_props(props: ConundrumObject,
                  children: Option<Vec<ParsedElement>>,
                  state: ArcState)
                  -> ConundrumModalResult<Self>
        where Self: Sized {
        let children = match children {
            Some(s) => Children(s),
            None => {
                state.write_arc().push_warning(ConundrumError::from_msg_and_details(
                    "Empty slide",
                    "A `CDRMXSlide` needs content between its tags: `<CDRMXSlide>…</CDRMXSlide>`.",
                ));
                Children::new_empty()
            }
        };
        let id: DOMId = match props.get_string("id", None) {
            Ok(x) => x.0.into(),
            Err(_) => state.write_arc().dom.new_id(),
        };
        Ok(CDRMXSlideComponent { id,
                                 options: CDRMXSlideOptions::from(props),
                                 children })
    }
}
