//! The host's arrays, asked for while a note compiles. The rules for datasets apply: see
//! [`dataset_provider`](crate::ecosystem::datasets::dataset_provider) for the threading.

use std::sync::Arc;

use parking_lot::RwLock;
use thiserror::Error;

/// An array, as the host stores it.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ArraySource {
    /// A NumPy `.npy` file.
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum ArrayProviderError {
    #[error("{message}")]
    Failed { message: String },
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for ArrayProviderError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        ArrayProviderError::Failed { message: error.reason }
    }
}

/// Gives the compiler the host's arrays by URL (`fluster-asset://array/heat-grid`).
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
pub trait ArrayProvider: Send + Sync {
    /// The array at `url`, or `None` when there's no such array.
    fn array(&self, url: String) -> Result<Option<ArraySource>, ArrayProviderError>;
}

static PROVIDER: RwLock<Option<Arc<dyn ArrayProvider>>> = RwLock::new(None);

/// Sets the host's provider, replacing any earlier one.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn set_array_provider(provider: Arc<dyn ArrayProvider>) {
    *PROVIDER.write() = Some(provider);
}

pub(crate) fn current_provider() -> Option<Arc<dyn ArrayProvider>> {
    PROVIDER.read().clone()
}
