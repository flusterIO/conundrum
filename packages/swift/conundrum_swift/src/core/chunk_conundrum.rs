use conundrum_lang::lang::runtime::{
    chunk_config::ChunkConundrumOptions,
    chunk_conundrum::{chunk_conundrum as chunk_conundrum_lang, ConundrumChunk},
    state::conundrum_error_variant::{ConundrumErrorVariant, ConundrumResult},
};
use tokio::task::spawn;

/// Splits a note into chunks for AI context and the vector store: the note is rendered to
/// Markdown, then split at headings, paragraphs and sentences. Each chunk records the headings
/// it sits under. Swift: `chunkConundrum(content:noteId:options:)`.
#[uniffi::export(async_runtime = "tokio")]
pub async fn chunk_conundrum(content: String,
                             note_id: Option<String>,
                             options: ChunkConundrumOptions)
                             -> ConundrumResult<Vec<ConundrumChunk>> {
    spawn(async move { chunk_conundrum_lang(&content, note_id, &options) }).await.map_err(|x| {
                                                                                     println!("Threading Error: {:#?}", x);
                                                                                     ConundrumErrorVariant::MultiThreadingError
                                                                                 })?
}
