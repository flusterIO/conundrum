//! The host's datasets, asked for while a note compiles.
//!
//! A host with a library of datasets (Fluster) sets a [`DatasetProvider`] once. When a plot or
//! table names a dataset that isn't registered or cached, the registry asks the provider for it by
//! the same URL the browser uses for the dataset (`fluster-asset://dataset/run-4`, from
//! `UIParams::asset_url`), reads it, and caches it under a byte budget.
//!
//! ## Threading
//!
//! Components render in parallel on rayon threads, so the provider is called from several threads
//! at once and never from the main thread. The registry holds no lock while it calls the provider,
//! and an implementation must not wait on the host's main thread: a note compiled there would wait
//! on itself. Failures come back as `Err` or `Ok(None)`, never as a panic.

use std::sync::Arc;

use parking_lot::RwLock;
use thiserror::Error;

/// A dataset's contents, as the host stores them.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct DatasetSource {
    pub bytes: Vec<u8>,
    /// One character; anything else is read as `,`.
    pub delimiter: String,
    pub has_header: bool,
    /// Changes whenever the contents do, e.g. the time it was last saved.
    pub version: String,
}

impl DatasetSource {
    pub fn delimiter_byte(&self) -> u8 {
        match self.delimiter.as_bytes() {
            [byte] => *byte,
            _ => b',',
        }
    }
}

#[derive(Debug, Clone, Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum DatasetProviderError {
    #[error("{message}")]
    Failed { message: String },
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for DatasetProviderError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        DatasetProviderError::Failed { message: error.reason }
    }
}

/// Gives the compiler the host's datasets by URL. See the module docs for the threading rules.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
pub trait DatasetProvider: Send + Sync {
    /// The dataset at `url`, or `None` when there's no such dataset.
    fn dataset(&self, url: String) -> Result<Option<DatasetSource>, DatasetProviderError>;
}

static PROVIDER: RwLock<Option<Arc<dyn DatasetProvider>>> = RwLock::new(None);

/// Sets the host's provider, replacing any earlier one.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn set_dataset_provider(provider: Arc<dyn DatasetProvider>) {
    *PROVIDER.write() = Some(provider);
}

pub(crate) fn current_provider() -> Option<Arc<dyn DatasetProvider>> {
    PROVIDER.read().clone()
}

#[cfg(test)]
pub(crate) fn clear_provider() {
    *PROVIDER.write() = None;
}
