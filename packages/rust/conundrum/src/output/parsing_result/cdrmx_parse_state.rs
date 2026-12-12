use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::output::html::dom::dom_id::DOMId;

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CDRMXParseState {
    pub presentation_id: DOMId,
    pub is_presentation_mode: bool,
    pub ordered_slide_ids: Vec<DOMId>,
}

impl CDRMXParseState {
    pub fn get_slide_count<T: From<usize>>(&self) -> T {
        T::from(self.ordered_slide_ids.len())
    }
}
