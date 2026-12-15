use winnow::{
    Parser,
    combinator::{opt, preceded},
    stream::{AsChar, Stream},
    token::{literal, take_till},
};

use crate::{
    lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ConundrumInput},
    output::html::dom::dom_id::DOMId,
    parsers::{
        markdown::links::link_destination::LinkDestination,
        parser_components::consume_white_space::consume_linear_space,
    },
};

fn ends_id(c: char) -> bool {
    c == ')' || c == '#' || AsChar::is_newline(c)
}

/// Matches `note:<id>` or `note:<id>#<dom id>`, then `)`.
pub fn note_link_target(input: &mut ConundrumInput) -> ConundrumModalResult<LinkDestination> {
    let start = input.input.checkpoint();
    literal("note:").void().parse_next(input).inspect_err(|_| {
                                                  input.input.reset(&start);
                                              })?;
    let note_id = take_till(1.., ends_id).parse_next(input).inspect_err(|_| {
                                                               input.input.reset(&start);
                                                           })?;
    let dom_id = opt(preceded('#', take_till(1.., ends_id))).parse_next(input).inspect_err(|_| {
                                                                                  input.input.reset(&start);
                                                                              })?;
    consume_linear_space(0..).parse_next(input).inspect_err(|_| {
                                                    input.input.reset(&start);
                                                })?;
    ')'.parse_next(input).inspect_err(|_| {
                              input.input.reset(&start);
                          })?;
    Ok(LinkDestination::Note { note_id: note_id.trim().to_string(),
                               dom_id: dom_id.map(|d: &str| DOMId::new(d.trim().to_string())) })
}
