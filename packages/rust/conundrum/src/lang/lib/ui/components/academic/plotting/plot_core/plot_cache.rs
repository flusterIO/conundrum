use std::{
    any::Any,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, LazyLock, Mutex},
};

use crate::{
    ecosystem::datasets::dataset_registry::dataset_for, lang::runtime::traits::conundrum_input::ArcState,
};

/// Cached plot data stays in memory for the life of the process. When it grows past this many
/// plots, it's cleared and rebuilt as plots render.
const MAX_ENTRIES: usize = 512;

type CacheEntry = Arc<dyn Any + Send + Sync>;

static PLOT_CACHE: LazyLock<Mutex<HashMap<u64, CacheEntry>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Forgets every plot's data, so the next compile builds it again.
pub fn clear_plot_cache() {
    if let Ok(mut cache) = PLOT_CACHE.lock() {
        cache.clear();
    }
}

/// ## Plot cache
///
/// Plots recompile on every keystroke when a note renders as it's typed, but their data only
/// changes when their own functions or data change. The key is a hash of:
///
/// - the plot's kind and its data properties, as written (functions, arrays, ranges, samples),
/// - the note's `Logic` blocks ([`LogicRuntime::fingerprint`](crate::parsers::conundrum::rhai::logic_runtime::LogicRuntime::fingerprint)),
///   since plot functions can call them,
/// - the contents of the dataset the plot reads, if any.
///
/// Theme, caption and layout properties aren't part of it, so changing them doesn't run any
/// Rhai.
pub fn plot_cache_key(res: &ArcState, kind: &str, data_props: &str, dataset: Option<&str>) -> u64 {
    let mut hasher = DefaultHasher::new();
    kind.hash(&mut hasher);
    data_props.hash(&mut hasher);
    res.read_arc().logic.fingerprint().hash(&mut hasher);
    if let Some(name) = dataset {
        name.trim().to_lowercase().hash(&mut hasher);
        dataset_for(res, name).map(|d| d.fingerprint).hash(&mut hasher);
    }
    hasher.finish()
}

/// The cached value for `key`, or the result of `build`, cached when it succeeds. Errors aren't
/// cached, so a fix shows up on the next render.
pub fn cached_plot_data<T: Send + Sync + 'static>(key: u64,
                                                  build: impl FnOnce() -> Result<T, String>)
                                                  -> Result<Arc<T>, String> {
    if let Some(hit) = PLOT_CACHE.lock().ok().and_then(|cache| cache.get(&key).cloned()) {
        if let Ok(value) = hit.downcast::<T>() {
            return Ok(value);
        }
    }
    let value = Arc::new(build()?);
    if let Ok(mut cache) = PLOT_CACHE.lock() {
        if cache.len() >= MAX_ENTRIES {
            cache.clear();
        }
        cache.insert(key, value.clone() as CacheEntry);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn builds_once_per_key() {
        let builds = AtomicUsize::new(0);
        let build = || {
            builds.fetch_add(1, Ordering::SeqCst);
            Ok(vec![1.0, 2.0])
        };
        let key = 0x5eed_cafe_u64;
        let a = cached_plot_data(key, build).unwrap();
        let b = cached_plot_data(key, build).unwrap();
        assert_eq!(a, b);
        assert_eq!(builds.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn errors_are_not_cached() {
        let key = 0xbad_u64;
        assert!(cached_plot_data::<Vec<f64>>(key, || Err("nope".to_string())).is_err());
        assert!(cached_plot_data(key, || Ok(vec![1.0])).is_ok());
    }
}
