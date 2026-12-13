use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::runtime::state::conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
    output::html::dom::dom_id::DOMId,
};

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CDRMXParseState {
    pub presentation_id: DOMId,
    pub presentation_mode: bool,
    pub ordered_slide_ids: Vec<DOMId>,
}

impl CDRMXParseState {
    pub fn get_slide_count<T: From<usize>>(&self) -> T {
        T::from(self.ordered_slide_ids.len())
    }
    pub fn index_of_slide_id<T: From<usize>>(&self, id: DOMId) -> ConundrumModalResult<T> {
        let n = self
            .ordered_slide_ids
            .iter()
            .position(|x| x.clone() == id.clone());
        if let Some(x) = n {
            Ok(T::from(x))
        } else {
            Err(ErrMode::Cut(ConundrumErrorVariant::CDRMXSlideNotFound(id)))
        }
    }
}
