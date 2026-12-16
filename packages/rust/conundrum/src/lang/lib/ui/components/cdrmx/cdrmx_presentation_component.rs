use std::sync::Arc;

use askama::Template;

use crate::{
    cdrmx::cdrmx_options::CDRMXOptions,
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            cdrmx::{
                cdrmx_presentation_template::CDRMXPresentationHTMLTemplate,
                cdrmx_slide_component::CDRMXSlideComponent,
            },
            component_trait::ConundrumComponent,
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
    },
    parsers::{conundrum::logic::object::object::ConundrumObject, react::conundrum_component::ConundrumComponentType},
};

/// A slideshow: its slides one at a time on a 16:9 stage, changed with the arrow keys or the
/// buttons under it.
///
/// In a note it's shown inline like any other component. A note whose front matter sets
/// `presentationMode: true`, or a `.cdrmx` file, is shown as the presentation, full window.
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
/// Without `CDRMXSlide` tags, the content is split into slides at each horizontal rule (`---`).
#[typeshare::typeshare]
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct CDRMXPresentationComponent {
    pub id: DOMId,
    #[serde(default = "Default::default")]
    pub options: CDRMXOptions,
    #[serde(default = "Vec::new")]
    pub slides: Vec<CDRMXSlideComponent>,
}

/// The slide an element is, if it's a `<CDRMXSlide>`.
fn as_slide(element: &ParsedElement) -> Option<&CDRMXSlideComponent> {
    let component = match element {
        ParsedElement::ReactComponentWithChildren(c) => &c.component,
        ParsedElement::ReactComponentSelfClosing(c) => &c.component,
        _ => return None,
    };
    match component {
        ConundrumComponentType::CDRMXSlide(s) => Some(s),
        _ => None,
    }
}

/// `elements`, with the ones `lift` matches taken out of the paragraphs that hold them.
///
/// A block right under a line of text, without a blank line between (a `<CDRMXSlide>`, a
/// `<CDRMXPresentation>`, a `---`), is read as the end of that text's paragraph, its terminator:
/// it's put after the paragraph instead, so it can be found among the elements.
pub fn lift_from_paragraphs(elements: Vec<ParsedElement>, lift: impl Fn(&ParsedElement) -> bool) -> Vec<ParsedElement> {
    let mut out = Vec::with_capacity(elements.len());
    for element in elements {
        match element {
            ParsedElement::MarkdownParagraph(mut p) if lift(&p.terminator) => {
                let terminator = std::mem::replace(&mut *p.terminator, ParsedElement::Text(String::from("\n")));
                out.push(ParsedElement::MarkdownParagraph(p));
                out.push(terminator);
            }
            other => out.push(other),
        }
    }
    out
}

/// True for an element that shows nothing: white space, a comment, or a paragraph of those.
fn is_blank(element: &ParsedElement) -> bool {
    match element {
        ParsedElement::Text(s) | ParsedElement::EscapedStr(s) => s.trim().is_empty(),
        ParsedElement::Comment(_) => true,
        ParsedElement::MarkdownParagraph(p) => p.children.0.iter().all(is_blank),
        ParsedElement::Children(c) => c.0.iter().all(is_blank),
        _ => false,
    }
}

impl CDRMXPresentationComponent {
    /// A presentation of `slides`, with the default options.
    pub fn of_slides(slides: Vec<CDRMXSlideComponent>, state: &ArcState) -> Self {
        let id = state.write_arc().dom.new_id();
        CDRMXPresentationComponent { id,
                                     options: CDRMXOptions::default(),
                                     slides }
    }

    /// A presentation written without tags: one slide for each list of elements.
    pub fn implicit(slides: Vec<Vec<ParsedElement>>, state: &ArcState) -> Self {
        let slides = slides.into_iter().map(|children| CDRMXSlideComponent::implicit(children, state)).collect();
        Self::of_slides(slides, state)
    }

    /// The slides in `children`: its `<CDRMXSlide>`s, or without any, the content split at each
    /// horizontal rule.
    fn slides_from_children(children: Vec<ParsedElement>, state: &ArcState) -> Vec<CDRMXSlideComponent> {
        let children = lift_from_paragraphs(children, |e| as_slide(e).is_some() || matches!(e, ParsedElement::Hr(_)));
        let tagged: Vec<CDRMXSlideComponent> = children.iter().filter_map(as_slide).cloned().collect();
        if !tagged.is_empty() {
            if children.iter().any(|c| as_slide(c).is_none() && !is_blank(c)) {
                state.write_arc().push_warning(ConundrumError::from_msg_and_details(
                    "Content outside a slide",
                    "A `CDRMXPresentation` with `CDRMXSlide` tags shows only its slides. Move the content into a `<CDRMXSlide>`, or remove the slide tags to split the presentation at each `---` instead.",
                ));
            }
            return tagged;
        }
        let mut groups: Vec<Vec<ParsedElement>> = vec![Vec::new()];
        for child in children {
            if matches!(child, ParsedElement::Hr(_)) {
                groups.push(Vec::new());
            } else if let Some(group) = groups.last_mut() {
                group.push(child);
            }
        }
        groups.into_iter()
              .filter(|g| g.iter().any(|e| !is_blank(e)))
              .map(|g| CDRMXSlideComponent::implicit(g, state))
              .collect()
    }

    /// The presentation as HTML. `presentation_mode` shows it full window, as the note's
    /// presentation.
    pub fn render_html(&self, presentation_mode: bool, state: ArcState) -> ConundrumModalResult<String> {
        let slides = self.slides
                         .iter()
                         .enumerate()
                         .map(|(i, s)| s.render_html(i, Arc::clone(&state)))
                         .collect::<ConundrumModalResult<Vec<String>>>()?;
        let templ = CDRMXPresentationHTMLTemplate { id: self.id.clone(),
                                                    attributes: self.options.html_attributes(self.slides.len()),
                                                    children: slides.join("\n"),
                                                    is_presentation_mode: presentation_mode };
        templ.render().map_err(|e| {
                          log::error!("Error rendering CDRMX Presentation: {:?}\nPresentation id: {:?}", e, self.id);
                          winnow::error::ErrMode::Cut(ConundrumErrorVariant::GeneralRenderError {
                              component_name: AnyComponentName::UserEmbedded(EmbeddableComponentName::CDRMXPresentation),
                              error_string: format!("{:?}", e),
                          })
                      })
    }
}

impl MarkdownComponentResult for CDRMXPresentationComponent {
    /// The slides separated by `---`, which reads back in as the same presentation.
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let slides = self.slides
                         .iter()
                         .map(|s| s.to_markdown(Arc::clone(&res)))
                         .collect::<ConundrumModalResult<Vec<String>>>()?;
        Ok(format!("\n{}\n", slides.join("\n\n---\n\n")))
    }
}

impl PlainTextComponentResult for CDRMXPresentationComponent {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        let slides = self.slides
                         .iter()
                         .map(|s| s.to_plain_text(Arc::clone(&res)))
                         .collect::<ConundrumModalResult<Vec<String>>>()?;
        Ok(format!("\n{}\n", slides.join("\n\n")))
    }
}

impl TerminalComponentResult for CDRMXPresentationComponent {
    /// Each slide in its own box.
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let count = self.slides.len();
        let slides = self.slides
                         .iter()
                         .enumerate()
                         .map(|(i, s)| s.render_terminal(i, count, Arc::clone(&res)))
                         .collect::<ConundrumModalResult<Vec<String>>>()?;
        Ok(slides.join("\n\n"))
    }
}

impl HtmlJsComponentResult for CDRMXPresentationComponent {
    fn to_html_js_component(&self, state: ArcState) -> ConundrumModalResult<String> {
        let presentation_mode = state.read_arc().is_presentation_mode();
        self.render_html(presentation_mode, state)
    }
}

impl ConundrumComponentResult for CDRMXPresentationComponent {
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

impl ConundrumComponent for CDRMXPresentationComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::CDRMXPresentation)
    }

    fn from_props(props: ConundrumObject,
                  children: Option<Vec<ParsedElement>>,
                  state: ArcState)
                  -> ConundrumModalResult<Self>
        where Self: Sized {
        let slides = Self::slides_from_children(children.unwrap_or_default(), &state);
        if slides.is_empty() {
            state.write_arc().push_warning(ConundrumError::from_msg_and_details(
                "Presentation without slides",
                "Write each slide between `<CDRMXSlide>` tags, or separate the slides with `---` lines.",
            ));
        }
        let id: DOMId = match props.get_string("id", None) {
            Ok(x) => x.0.into(),
            Err(_) => state.write_arc().dom.new_id(),
        };
        Ok(CDRMXPresentationComponent { id,
                                        options: CDRMXOptions::from(props),
                                        slides })
    }
}
