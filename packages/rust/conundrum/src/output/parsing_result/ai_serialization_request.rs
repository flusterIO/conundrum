use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::parsers::markdown::code_block::code_block_model::GeneralCodeBlock;

#[typeshare]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum AiSerializationRequestType {
    CreateNoteSpecificStudyGuide,
    SummarizeNote,
    RecommendResearch,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct AiSerializationRequestPhase1 {
    pub parsing_result: GeneralCodeBlock,
}
