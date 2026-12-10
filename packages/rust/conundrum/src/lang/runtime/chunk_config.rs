use std::sync::Arc;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

pub fn default_max_chunk() -> u32 {
    500
}

/// How [`crate::lang::runtime::chunk_conundrum::chunk_conundrum`] splits a note.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ChunkConundrumOptions {
    /// The largest chunk, in characters.
    #[serde(default = "default_max_chunk")]
    pub max_chunk_size: u32,
    /// Characters each chunk repeats from the end of the one before it, so text cut at a
    /// boundary keeps some context. Must be smaller than `max_chunk_size` (larger values are
    /// clamped).
    #[serde(default)]
    pub overlap: u32,
}

impl Default for ChunkConundrumOptions {
    fn default() -> Self {
        Self { max_chunk_size: default_max_chunk(),
               overlap: 0 }
    }
}

pub type ArcRwLockChunkOpts = Arc<RwLock<ChunkConundrumOptions>>;
