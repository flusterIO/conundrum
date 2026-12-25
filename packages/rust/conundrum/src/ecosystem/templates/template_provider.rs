//! Where templates come from. The host keeps them and fills them in, so that a template gives the
//! same text in a note as everywhere else the host uses it.
//!
//! The provider is called from any thread, several at once, and never with a lock held. It must not
//! wait on the host's main thread: a note compiled there would wait on itself.

use std::sync::{Arc, LazyLock};

use parking_lot::RwLock;
use thiserror::Error;

/// A template's text, ready to be read as Conundrum.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct FilledTemplate {
    pub text: String,
    /// Something the note's author should know, though the template still shows.
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum TemplateProviderError {
    /// Why the template can't be filled in, as a sentence for the note's author.
    #[error("{message}")]
    Failed { message: String },
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for TemplateProviderError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        TemplateProviderError::Failed { message: error.reason }
    }
}

#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
pub trait TemplateProvider: Send + Sync {
    /// The template `id`, filled in with `data`, a JSON object. `None` when there's no such
    /// template.
    fn fill(&self, id: String, data: String) -> Result<Option<FilledTemplate>, TemplateProviderError>;
}

static PROVIDER: LazyLock<RwLock<Option<Arc<dyn TemplateProvider>>>> = LazyLock::new(RwLock::default);

/// Sets where templates come from, replacing any earlier provider.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn set_template_provider(provider: Arc<dyn TemplateProvider>) {
    *PROVIDER.write() = Some(provider);
}

pub(crate) fn template_provider() -> Option<Arc<dyn TemplateProvider>> {
    PROVIDER.read().clone()
}
