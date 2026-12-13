use std::sync::Arc;

use askama::Template;
use serde::Serialize;
use typeshare::typeshare;
use winnow::{
    Parser,
    combinator::{alt, delimited},
    error::ErrMode,
    stream::Stream,
    token::take_while,
};

use crate::{
    lang::{
        lib::ui::ui_types::children::Children,
        runtime::{
            parse_conundrum_string::parse_elements,
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
            },
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                html_js_component_result::HtmlJsComponentResult,
                mdx_component_result::MdxComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::{
        general::component_constants::{
            any_component_id::AnyComponentName,
            auto_inserted_component_name::AutoInsertedComponentName,
        },
        output_components::output_utils::javascript_null_prop,
    },
    parsers::{
        markdown::links::{
            audio_timestamp::audio_timestamp_link_target, cdrmx_slide_link::link_to_cdrmx_slide,
            general_link_target::general_link_target, link_by_dom_id::link_by_dom_id_target,
            markdown_link_target::MarkdownLinkTarget, video_timestamp::video_timestamp_link_target,
        },
        parser_trait::ConundrumParser,
    },
};

#[typeshare]
#[derive(Debug, Serialize, Clone)]
pub struct MarkdownLinkResultStringified {
    pub text: String,
    pub url: MarkdownLinkTarget,
}

#[typeshare]
#[derive(Debug, Serialize, serde::Deserialize, Clone)]
pub struct MarkdownLinkResult {
    pub text: Children,
    pub url: MarkdownLinkTarget,
}

impl MarkdownLinkResult {
    pub fn to_stringified_result(
        &self,
        state: ArcState,
    ) -> ConundrumModalResult<MarkdownLinkResultStringified> {
        let res = self.text.render(state)?;
        Ok(MarkdownLinkResultStringified {
            text: res,
            url: self.url.clone(),
        })
    }
}

impl PlainTextComponentResult for MarkdownLinkResult {
    fn to_plain_text(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.text.render(res)
    }
}

impl HtmlJsComponentResult for MarkdownLinkResult {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self.url.clone() {
            MarkdownLinkTarget::CDRMXSlide(n) => n.render().map_err(|e| {
                log::error!("Render Error: {:?}", e);
                ErrMode::Cut(ConundrumErrorVariant::GeneralRenderError {
                    component_name: AnyComponentName::AutoInserted(
                        AutoInsertedComponentName::CDRMXSlideLink,
                    ),
                    error_string: format!("{:?}", e),
                })
            }),
            _ => Ok(format!(
                "<a href=\"{}\"{}>{}</a>",
                self.url.to_html_js_component(Arc::clone(&res))?,
                self.url.html_link_attributes(),
                self.text.render(Arc::clone(&res))?
            )),
        }
    }
}

impl MdxComponentResult for MarkdownLinkResult {
    fn to_mdx_component(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(format!(
            "<{} data={{{}}} />",
            AutoInsertedComponentName::AutoInsertedMarkdownLink,
            serde_json::to_string(self).unwrap_or(javascript_null_prop())
        ))
    }
}

impl ConundrumParser<MarkdownLinkResult> for MarkdownLinkResult {
    fn parse_input_string<'a>(
        input: &mut ConundrumInput<'a>,
    ) -> ConundrumModalResult<MarkdownLinkResult> {
        let start = input.input.checkpoint();
        let text = delimited('[', take_while(1.., |c| c != ']' && c != '\n'), ']')
            .parse_next(input)
            .inspect_err(|_| {
                input.input.reset(&start);
            })?;

        '('.parse_next(input).inspect_err(|_| {
            input.input.reset(&start);
        })?;
        let url: MarkdownLinkTarget = alt((
            link_by_dom_id_target,
            audio_timestamp_link_target,
            video_timestamp_link_target,
            link_to_cdrmx_slide,
            general_link_target,
        ))
        .parse_next(input)?;

        let state = Arc::clone(&input.state);

        let mut nested_state = ConundrumInput { input: text, state };
        let res = parse_elements(&mut nested_state)?;

        Ok(MarkdownLinkResult {
            text: Children(res),
            url,
        })
    }

    fn matches_first_char(char: char) -> bool {
        char == '['
    }
}

impl crate::lang::runtime::traits::markdown_component_result::MarkdownComponentResult
    for MarkdownLinkResult
{
    fn to_markdown(&self, res: ArcState) -> ConundrumModalResult<String> {
        let href = match &self.url {
            MarkdownLinkTarget::NoteId(id) => format!("note:{}", id),
            other => other.to_html_js_component(Arc::clone(&res))?,
        };
        Ok(format!("[{}]({})", self.text.render(res)?, href))
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    use super::*;

    #[test]
    fn markdown_text() {
        let test_input = "[My text here](https://google.com)";
        let mut wrapped = wrap_test_conundrum_content(test_input);
        let res = MarkdownLinkResult::parse_input_string(&mut wrapped)
            .expect("Parses markdown link without throwing an error.");

        assert!(
            res.text
                .render(Arc::clone(&wrapped.state))
                .is_ok_and(|c| c == "My text here"),
            "Finds the proper text in the markdown link"
        );
        assert!(
            res.url == "https://google.com",
            "Finds the proper url when the markdown link is simple and formatted properly."
        )
        // assert_eq!(result, 4);
    }
}
