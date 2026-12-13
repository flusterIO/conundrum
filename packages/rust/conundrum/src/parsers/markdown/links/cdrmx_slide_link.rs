use serde::{Deserialize, Serialize};
use winnow::{Parser, stream::Stream, token::literal};

use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::conundrum_input::ConundrumInput,
    },
    output::html::dom::dom_id::DOMId,
    parsers::{
        markdown::links::markdown_link_target::MarkdownLinkTarget,
        parser_components::consume_white_space::consume_linear_space,
    },
};

use winnow::ascii::alphanumeric1;

pub fn link_to_cdrmx_slide(input: &mut ConundrumInput) -> ConundrumModalResult<MarkdownLinkTarget> {
    let start = input.input.checkpoint();
    literal("slide:")
        .void()
        .parse_next(input)
        .inspect_err(|_| {
            input.input.reset(&start);
        })?;
    let target_id = alphanumeric1
        .map(|c: &str| DOMId(c.to_string()))
        .parse_next(input)
        .inspect_err(|_| {
            input.input.reset(&start);
        })?;
    consume_linear_space(0..)
        .parse_next(input)
        .inspect_err(|_| {
            input.input.reset(&start);
        })?;
    ')'.parse_next(input).inspect_err(|_| {
        input.input.reset(&start);
    })?;
    Ok(MarkdownLinkTarget::DomId(target_id))
}

/// # CDRMXSlideLinkElement
///
/// ```askama
/// <cdrmx-slide-link href="{{href}}">{{children}}</cdrmx-slide-link>
/// ```
#[typeshare::typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, askama::Template)]
#[template(ext = "html", escape = "none", in_doc = true)]
pub struct CDRMXSlideLinkElement {
    pub href: String,
    pub children: String,
}
