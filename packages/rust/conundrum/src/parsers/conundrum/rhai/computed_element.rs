//! The elements whose output is computed with Rhai: `<Logic>` blocks and `<Plot />`s.
//!
//! They have their own parser (rather than going through the component registry) because a
//! `<Logic>` block's children are code, not Markdown.

use serde::{Deserialize, Serialize};
use winnow::{Parser, combinator::alt};

use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::{
            conundrum_input::{ArcState, ConundrumInput},
            html_js_component_result::HtmlJsComponentResult,
            markdown_component_result::MarkdownComponentResult,
            mdx_component_result::MdxComponentResult,
            plain_text_component_result::PlainTextComponentResult,
        },
    },
    parsers::{
        conundrum::rhai::{logic_block::LogicBlock, plot::PlotComponent},
        parser_trait::ConundrumParser,
    },
};

#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "tag", content = "content")]
pub enum ComputedElement {
    Logic(LogicBlock),
    Plot(PlotComponent),
}

impl ComputedElement {
    pub fn is_block_level(&self) -> bool {
        match self {
            ComputedElement::Logic(l) => l.is_block_level(),
            ComputedElement::Plot(p) => p.is_block_level(),
        }
    }
}

impl ConundrumParser<ComputedElement> for ComputedElement {
    fn parse_input_string(input: &mut ConundrumInput) -> ConundrumModalResult<ComputedElement> {
        alt((LogicBlock::parse.map(ComputedElement::Logic), PlotComponent::parse.map(ComputedElement::Plot))).parse_next(input)
    }

    fn matches_first_char(char: char) -> bool {
        char == '<'
    }
}

impl HtmlJsComponentResult for ComputedElement {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ComputedElement::Logic(l) => l.to_html(res),
            ComputedElement::Plot(p) => p.to_html(res),
        }
    }
}

impl MdxComponentResult for ComputedElement {
    fn to_mdx_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.to_html_js_component(res)
    }
}

impl MarkdownComponentResult for ComputedElement {
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ComputedElement::Logic(l) => l.to_markdown(res),
            ComputedElement::Plot(p) => p.to_markdown(res),
        }
    }
}

impl PlainTextComponentResult for ComputedElement {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ComputedElement::Logic(l) => l.to_plain_text(res),
            ComputedElement::Plot(p) => p.to_plain_text(res),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{lang::runtime::parse_conundrum_string::parse_elements, testing::wrap_test_content::wrap_test_conundrum_content};

    #[test]
    fn functions_reach_later_blocks_and_plots() {
        let content = "<Logic render=\"code\">\nfn cube(x) { x * x * x }\n</Logic>\n\n<Logic>\ncube(3)\n</Logic>\n\n<Plot fn={(x) => cube(x)} xMin={-2} xMax={2} />\n";
        let mut input = wrap_test_conundrum_content(content);
        let elements = parse_elements(&mut input).expect("Parses the note");
        let html: String = elements.iter()
                                   .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                                   .collect();
        assert!(html.contains(">27<"), "The second block shows cube(3): {}", html);
        assert!(html.contains("<svg"), "The plot renders");
    }
}
