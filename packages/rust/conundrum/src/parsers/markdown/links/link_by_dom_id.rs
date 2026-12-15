use winnow::{Parser, stream::Stream, token::{literal, take_while}};

use crate::{
    lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    output::html::dom::dom_id::DOMId,
    parsers::{
        markdown::links::audio_timestamp::is_media_id_char,
        markdown::links::link_destination::LinkDestination,
        parser_components::consume_white_space::consume_linear_space,
    },
};

pub fn link_by_dom_id_target(input: &mut ConundrumInput) -> ConundrumModalResult<LinkDestination> {
    let start = input.input.checkpoint();
    literal("id:").void().parse_next(input).inspect_err(|_| {
                                                input.input.reset(&start);
                                            })?;
    let target_id = take_while(1.., is_media_id_char)
        .map(|c: &str| DOMId(c.to_string())).parse_next(input).inspect_err(|_| {
                                                                                            input.input.reset(&start);
                                                                                        })?;
    consume_linear_space(0..).parse_next(input).inspect_err(|_| {
                                                    input.input.reset(&start);
                                                })?;
    ')'.parse_next(input).inspect_err(|_| {
                              input.input.reset(&start);
                          })?;
    Ok(LinkDestination::DomId(target_id))
}
