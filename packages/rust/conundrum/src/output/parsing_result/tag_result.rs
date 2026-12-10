use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct TagResult {
    pub body: String,
}
