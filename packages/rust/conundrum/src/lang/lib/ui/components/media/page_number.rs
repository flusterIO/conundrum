use winnow::error::ErrMode;

use crate::{
    lang::runtime::state::{
        conundrum_error::ConundrumError,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
    },
    parsers::conundrum::logic::{number::conundrum_number::ConundrumNumber, object::object::ConundrumObject},
};

/// The `page` property of a component that shows one page of something, like `Paper` and `PDF`: a
/// whole number from 1, which is also the default. `kind` names the page in the error, like `paper`.
pub fn page_number_from_props(props: &ConundrumObject, kind: &str) -> ConundrumModalResult<u32> {
    if !props.data.contains_key("page") {
        return Ok(1);
    }
    match props.get_number("page", None) {
        Ok(ConundrumNumber::Int(n)) => u32::try_from(n.0).ok().filter(|page| *page >= 1),
        _ => None,
    }.ok_or_else(|| {
         ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
             &format!("Invalid {} page", kind),
             "`page` is a whole number, and the first page is 1, like `page={2}`.",
         )))
     })
}
