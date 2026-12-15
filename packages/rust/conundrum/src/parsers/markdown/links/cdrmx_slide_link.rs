use winnow::{Parser, stream::Stream, token::{literal, take_while}};

use crate::{
    lang::runtime::{
        state::conundrum_error_variant::ConundrumModalResult,
        traits::conundrum_input::ConundrumInput,
    },
    output::html::dom::dom_id::DOMId,
    parsers::{
        markdown::links::audio_timestamp::is_media_id_char,
        markdown::links::link_destination::LinkDestination,
        parser_components::consume_white_space::consume_linear_space,
    },
};


pub fn link_to_cdrmx_slide(input: &mut ConundrumInput) -> ConundrumModalResult<LinkDestination> {
    let start = input.input.checkpoint();
    literal("slide:")
        .void()
        .parse_next(input)
        .inspect_err(|_| {
            input.input.reset(&start);
        })?;
    let target_id = take_while(1.., is_media_id_char)
        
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
    Ok(LinkDestination::Slide(target_id))
}
