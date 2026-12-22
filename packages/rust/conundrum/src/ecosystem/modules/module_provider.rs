//! Where modules that aren't built in come from.
//!
//! A host sets a [`ModuleProvider`] under a name: Fluster's is `fluster`, so
//! `import "fluster/lab" as lab;` asks it for `lab`.
//!
//! The provider is called from any thread, several at once, and never with a lock held. It must not
//! wait on the host's main thread: a note compiled there would wait on itself.

use std::{collections::HashMap, sync::{Arc, LazyLock}};

use parking_lot::RwLock;
use thiserror::Error;

#[derive(Debug, Clone, Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum ModuleProviderError {
    #[error("{message}")]
    Failed { message: String },
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for ModuleProviderError {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        ModuleProviderError::Failed { message: error.reason }
    }
}

#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
pub trait ModuleProvider: Send + Sync {
    /// The Rhai code of the module at `path` (`lab`), or `None` when there's no such module.
    fn module(&self, path: String) -> Result<Option<String>, ModuleProviderError>;
}

#[derive(Default)]
struct Providers {
    named: HashMap<String, Arc<dyn ModuleProvider>>,
    /// Answers for every name that has no provider of its own.
    fallback: Option<Arc<dyn ModuleProvider>>,
}

static PROVIDERS: LazyLock<RwLock<Providers>> = LazyLock::new(RwLock::default);

/// Sets the provider for imports that start with `<name>/`, replacing any earlier one.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn set_module_provider(name: String, provider: Arc<dyn ModuleProvider>) {
    PROVIDERS.write().named.insert(name, provider);
    super::module_registry::invalidate_all_modules();
}

/// Sets the provider for every name without one of its own, as the CLI does for the files near a
/// note.
pub fn set_fallback_module_provider(provider: Option<Arc<dyn ModuleProvider>>) {
    PROVIDERS.write().fallback = provider;
    super::module_registry::invalidate_all_modules();
}

pub(crate) fn provider_named(name: &str) -> Option<Arc<dyn ModuleProvider>> {
    let providers = PROVIDERS.read();
    providers.named.get(name).or(providers.fallback.as_ref()).cloned()
}

#[cfg(test)]
pub(crate) fn remove_module_provider(name: &str) {
    PROVIDERS.write().named.remove(name);
    super::module_registry::invalidate_all_modules();
}
