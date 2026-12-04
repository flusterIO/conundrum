use askama::Template;
use serde::Serialize;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                academic::figure_reference::{
                    figure_caption::figure_dom_id, figure_reference_html_templ::FigureRefHtmlTempl,
                },
                component_trait::ConundrumComponent,
            },
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::general::component_constants::{
        any_component_id::AnyComponentName, component_names::EmbeddableComponentName,
    },
    parsers::conundrum::logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
};

/// ## Example Usage
///
/// ```mdx
/// <Image src="/growth.png" id="growth" caption="Bacterial growth over 24 hours." />
///
/// <SurfacePlot id="saddle" z={(x, y) => x ** 2 - y ** 2} />
///
/// The growth in Figure <FigRef id="growth" /> slows down, while Figure <FigRef id="saddle" />
/// ...
/// ```
///
/// Figures are the images and plots with an `id`. They're numbered in the order they appear, and
/// their captions start with `Figure n`. `FigRef` writes that number, linked to the figure, so
/// references stay right when figures move.
///
/// Like `EqRef`, the index is zero based everywhere a developer handles it, and shown one based.
#[typeshare::typeshare]
#[derive(Serialize, serde::Deserialize, Debug, Clone)]
pub struct FigureReference {
    /// The `id` of the image or plot to reference.
    pub id: ConundrumString,
}

impl FigureReference {
    /// Returns the `0` based index of the figure.
    pub fn get_figure_index(&self, res: ArcState) -> ConundrumModalResult<u32> {
        let state = res.read_arc();
        state.data.fig_ref_map.get(self.id.0.trim()).cloned().ok_or_else(|| {
              ErrMode::Cut(ConundrumErrorVariant::UserFacingGeneralParserError(ConundrumError::from_msg_and_details("Could not find figure", format!("Conundrum was trying to find a figure with the id of '{}' and couldn't find one in this document. Give an image or a plot `id=\"{}\"` to number it.", self.id.0, self.id.0).as_str())))
          })
    }
}

impl HtmlJsComponentResult for FigureReference {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let templ = FigureRefHtmlTempl { idx: self.get_figure_index(res)? + 1,
                                         target: figure_dom_id(&self.id.0) };
        templ.render().map_err(|e| {
                    eprintln!("Error: {:#?}", e);
                    ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                })
    }
}

impl MarkdownComponentResult for FigureReference {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.get_figure_index(res).map(|i| (i + 1).to_string())
    }
}

impl PlainTextComponentResult for FigureReference {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.get_figure_index(res).map(|i| (i + 1).to_string())
    }
}

impl ConundrumComponentResult for FigureReference {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        if state.targets_html_js() {
            drop(state);
            self.to_html_js_component(res)
        } else if state.is_plain_text() {
            drop(state);
            self.to_plain_text(res)
        } else {
            drop(state);
            self.to_markdown(res)
        }
    }
}

impl ConundrumComponent for FigureReference {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::FigRef)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, _: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let id = ConundrumString::from_jsx_props(&props, "id")?;
        Ok(FigureReference { id })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        lang::{
            lib::ui::components::academic::figure_reference::figure_caption::register_figure,
            runtime::{parse_conundrum_string::parse_elements, traits::html_js_component_result::HtmlJsComponentResult},
        },
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    #[test]
    fn references_figures_by_id() {
        let mut input = wrap_test_conundrum_content("See <FigRef id=\"second\" />.\n");
        register_figure(&input.state, Some("first"));
        register_figure(&input.state, Some("second"));
        register_figure(&input.state, Some("first"));
        let elements = parse_elements(&mut input).expect("Parses");
        let html: String = elements.iter()
                                   .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                                   .collect();
        assert!(html.contains(">2</a>") && html.contains("#fig-second"), "{}", html);
    }
}
