use fake::Dummy;

use crate::vector::models::date_time::schedule::time_block::TimeBlock;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, specta::Type, Dummy)]
pub enum TimeBlockOrDuration {
    TimeBlock(TimeBlock),
    Duration(f32),
}
