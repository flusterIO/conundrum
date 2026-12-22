//! Modules kept between compiles: their code, until the host says it changed, and the loaded
//! modules, by everything they were made from.

use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    sync::{Arc, LazyLock},
};

use parking_lot::Mutex;
use rhai::{Module, Shared};

use crate::ecosystem::modules::{module_name::ModulePath, module_provider::provider_named};

/// How much module code may be kept, counted by the size of the source.
pub const MODULE_CACHE_BUDGET_BYTES: usize = 16 * 1024 * 1024;

/// What was found under a name. Two equal versions mean the same code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Version {
    Found(u128),
    Missing,
    /// The provider failed, which may pass, so this never counts as unchanged.
    Failed,
}

#[derive(Debug, Clone)]
pub(crate) enum Fetched {
    Found { source: Arc<str>, version: u128 },
    Missing,
    /// No provider has this name.
    NoProvider,
    Failed(String),
}

impl Fetched {
    pub fn version(&self) -> Version {
        match self {
            Fetched::Found { version, .. } => Version::Found(*version),
            Fetched::Missing | Fetched::NoProvider => Version::Missing,
            Fetched::Failed(_) => Version::Failed,
        }
    }
}

/// 128 bits, because two modules with one hash would silently run the wrong code.
pub(crate) fn hash128(value: impl Hash) -> u128 {
    let half = |seed: u8| {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        seed.hash(&mut hasher);
        value.hash(&mut hasher);
        hasher.finish()
    };
    (u128::from(half(0)) << 64) | u128::from(half(1))
}

struct Kept<T> {
    value: T,
    bytes: usize,
    last_used: u64,
}

/// Values by key under a byte budget, least recently used dropped first.
struct Shelf<K, T> {
    kept: HashMap<K, Kept<T>>,
    bytes: usize,
    clock: u64,
}

impl<K: Hash + Eq + Clone, T: Clone> Shelf<K, T> {
    fn new() -> Self {
        Shelf { kept: HashMap::new(),
                bytes: 0,
                clock: 0 }
    }

    fn get(&mut self, key: &K) -> Option<T> {
        self.clock += 1;
        let now = self.clock;
        let kept = self.kept.get_mut(key)?;
        kept.last_used = now;
        Some(kept.value.clone())
    }

    fn remove(&mut self, key: &K) {
        if let Some(old) = self.kept.remove(key) {
            self.bytes -= old.bytes;
        }
    }

    fn insert(&mut self, key: K, value: T, bytes: usize) {
        self.remove(&key);
        if bytes > MODULE_CACHE_BUDGET_BYTES {
            return;
        }
        while self.bytes + bytes > MODULE_CACHE_BUDGET_BYTES {
            let Some(oldest) = self.kept.iter().min_by_key(|(_, k)| k.last_used).map(|(k, _)| k.clone()) else {
                break;
            };
            self.remove(&oldest);
        }
        self.clock += 1;
        self.bytes += bytes;
        self.kept.insert(key, Kept { value,
                                     bytes,
                                     last_used: self.clock });
    }
}

struct Registry {
    sources: Shelf<String, (Arc<str>, u128)>,
    loaded: Shelf<u128, Shared<Module>>,
    /// Goes up with every invalidation, so code fetched before one isn't kept after it.
    generation: u64,
}

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(|| {
    Mutex::new(Registry { sources: Shelf::new(),
                          loaded: Shelf::new(),
                          generation: 0 })
});

/// Forgets a module (`fluster/lab`) because the host changed, added or removed it.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn invalidate_module(name: String) {
    let mut registry = REGISTRY.lock();
    registry.sources.remove(&name);
    registry.generation += 1;
}

/// Forgets every module's code, for hosts that can't tell which changed.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn invalidate_all_modules() {
    let mut registry = REGISTRY.lock();
    registry.sources = Shelf::new();
    registry.generation += 1;
}

/// The code of a module from a provider: kept, or asked for with no lock held.
pub(crate) fn fetch(name: &str) -> Fetched {
    let Ok(ModulePath::Provided { provider, path }) = ModulePath::parse(name) else {
        return Fetched::Missing;
    };
    let generation = {
        let mut registry = REGISTRY.lock();
        if let Some((source, version)) = registry.sources.get(&name.to_string()) {
            return Fetched::Found { source, version };
        }
        registry.generation
    };
    let Some(provider) = provider_named(&provider) else {
        return Fetched::NoProvider;
    };
    match provider.module(path) {
        Ok(Some(source)) => {
            let source: Arc<str> = source.into();
            let version = hash128(&*source);
            let mut registry = REGISTRY.lock();
            if registry.generation == generation {
                registry.sources.insert(name.to_string(), (Arc::clone(&source), version), source.len());
            }
            Fetched::Found { source, version }
        }
        Ok(None) => Fetched::Missing,
        Err(error) => Fetched::Failed(error.to_string()),
    }
}

pub(crate) fn loaded(key: u128) -> Option<Shared<Module>> {
    REGISTRY.lock().loaded.get(&key)
}

pub(crate) fn keep_loaded(key: u128, module: &Shared<Module>, bytes: usize) {
    REGISTRY.lock().loaded.insert(key, module.clone(), bytes);
}
