use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[typeshare]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CitationSummaryData {
    citation_key: String,
    body: String,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CitationResult {
    /// The parsed citation key.
    pub citation_key: String,
    /// The complete bibtex entry
    pub idx: u8,
}
