//! The datasets notes can refer to by name.
//!
//! Two kinds:
//!
//! - **Pinned**: registered by the host before compiling ([`register_dataset`]), as the CLI does
//!   for the CSV and TSV files next to a note, and the wasm build does. Never dropped.
//! - **Cached**: asked for while compiling from the host's [`DatasetProvider`], by URL, and kept
//!   under a byte budget ([`DATASET_CACHE_BUDGET_BYTES`]), least recently used dropped first.
//!   [`invalidate_dataset`] drops one when the host changes it.
//!
//! The provider is never called with a lock held: components render in parallel, and a lock held
//! across a slow call would stall every other render.

use std::{
    collections::{HashMap, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::{Arc, LazyLock},
};

use parking_lot::Mutex;

use crate::ecosystem::datasets::dataset::{Dataset, DatasetError};

/// How much memory cached datasets may take.
pub const DATASET_CACHE_BUDGET_BYTES: usize = 64 * 1024 * 1024;

/// A dataset, with a fingerprint of its contents so cached plot data can tell when it changed.
pub struct RegisteredDataset {
    pub dataset: Dataset,
    pub fingerprint: u64,
}

struct CachedDataset {
    dataset: Arc<RegisteredDataset>,
    bytes: usize,
    last_used: u64,
}

/// A fetch from the provider that others asking for the same dataset wait on.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct Flight {
    generation: u64,
    result: Mutex<Option<Option<Arc<RegisteredDataset>>>>,
    done: parking_lot::Condvar,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Flight {
    fn wait(&self) -> Option<Arc<RegisteredDataset>> {
        let mut result = self.result.lock();
        while result.is_none() {
            self.done.wait(&mut result);
        }
        result.clone().flatten()
    }

    fn finish(&self, value: Option<Arc<RegisteredDataset>>) {
        *self.result.lock() = Some(value);
        self.done.notify_all();
    }
}

struct Registry {
    pinned: HashMap<String, Arc<RegisteredDataset>>,
    cached: HashMap<String, CachedDataset>,
    cached_bytes: usize,
    budget: usize,
    clock: u64,
    generations: HashMap<String, u64>,
    in_flight: HashMap<String, Arc<Flight>>,
}

impl Registry {
    fn generation(&self, key: &str) -> u64 {
        self.generations.get(key).copied().unwrap_or(0)
    }

    fn remove_cached(&mut self, key: &str) {
        if let Some(old) = self.cached.remove(key) {
            self.cached_bytes -= old.bytes;
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn insert_cached(&mut self, key: String, dataset: Arc<RegisteredDataset>) {
        let bytes = dataset.dataset.estimated_bytes();
        self.remove_cached(&key);
        if bytes > self.budget {
            return;
        }
        while self.cached_bytes + bytes > self.budget {
            let Some(oldest) = self.cached.iter().min_by_key(|(_, c)| c.last_used).map(|(k, _)| k.clone()) else {
                break;
            };
            self.remove_cached(&oldest);
        }
        self.clock += 1;
        self.cached_bytes += bytes;
        self.cached.insert(key, CachedDataset { dataset,
                                                bytes,
                                                last_used: self.clock });
    }
}

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(|| {
    Mutex::new(Registry { pinned: HashMap::new(),
                          cached: HashMap::new(),
                          cached_bytes: 0,
                          budget: DATASET_CACHE_BUDGET_BYTES,
                          clock: 0,
                          generations: HashMap::new(),
                          in_flight: HashMap::new() })
});

fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

fn fingerprint_of(dataset: &Dataset) -> u64 {
    let mut hasher = DefaultHasher::new();
    for column in &dataset.columns {
        column.name.hash(&mut hasher);
        column.values.hash(&mut hasher);
    }
    hasher.finish()
}

/// Makes `dataset` available to notes as `data="<name>"`, replacing any dataset with that name.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn register_dataset(dataset: Dataset) {
    let fingerprint = fingerprint_of(&dataset);
    REGISTRY.lock().pinned.insert(key(&dataset.name),
                                  Arc::new(RegisteredDataset { dataset,
                                                               fingerprint }));
}

/// Reads CSV text (with a header row) and registers it under `name`.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn register_dataset_csv(name: String, csv: String) -> Result<(), DatasetError> {
    register_dataset(Dataset::from_csv(&name, &csv)?);
    Ok(())
}

/// Removes a registered dataset. Notes that use it show a "no dataset" message on their next
/// render.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn remove_dataset(name: String) {
    REGISTRY.lock().pinned.remove(&key(&name));
}

/// Drops a dataset from the cache because the host changed or removed it, so the next render asks
/// the provider again. A fetch already under way when this is called isn't cached.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn invalidate_dataset(name: String) {
    let key = key(&name);
    let mut registry = REGISTRY.lock();
    registry.remove_cached(&key);
    *registry.generations.entry(key).or_insert(0) += 1;
}

/// The names of every registered or cached dataset.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn registered_dataset_names() -> Vec<String> {
    let registry = REGISTRY.lock();
    let mut names: Vec<String> = registry.pinned
                                         .values()
                                         .chain(registry.cached.values().map(|c| &c.dataset))
                                         .map(|d| d.dataset.name.clone())
                                         .collect();
    names.sort();
    names.dedup();
    names
}

/// A dataset by name, ignoring case: a registered one, else a cached one, else (with a `url` and
/// a provider) the host's, which is then cached.
pub fn get_dataset(name: &str, url: Option<&str>) -> Option<Arc<RegisteredDataset>> {
    let key = key(name);
    #[cfg(not(target_arch = "wasm32"))]
    let provider = crate::ecosystem::datasets::dataset_provider::current_provider();
    let (flight, generation): (Arc<Flight>, u64) = {
        let mut registry = REGISTRY.lock();
        if let Some(pinned) = registry.pinned.get(&key) {
            return Some(pinned.clone());
        }
        registry.clock += 1;
        let now = registry.clock;
        if let Some(cached) = registry.cached.get_mut(&key) {
            cached.last_used = now;
            return Some(cached.dataset.clone());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = url;
            return None;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            url?;
            provider.as_ref()?;
            let generation = registry.generation(&key);
            if let Some(flight) = registry.in_flight.get(&key).filter(|f| f.generation == generation).cloned() {
                drop(registry);
                return flight.wait();
            }
            let flight = Arc::new(Flight { generation,
                                           result: Mutex::new(None),
                                           done: parking_lot::Condvar::new() });
            registry.in_flight.insert(key.clone(), flight.clone());
            (flight, generation)
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let fetched = fetch_off_the_render_threads(provider?, name, url?);
        {
            let mut registry = REGISTRY.lock();
            if registry.in_flight.get(&key).is_some_and(|f| Arc::ptr_eq(f, &flight)) {
                registry.in_flight.remove(&key);
            }
            if let Some(dataset) = &fetched {
                if registry.generation(&key) == generation {
                    registry.insert_cached(key, dataset.clone());
                }
            }
        }
        flight.finish(fetched.clone());
        fetched
    }
}

/// The dataset a component in this note names. With a host asset library
/// (`UIParams::asset_base_url`), the host's provider is asked for it by its library URL. Reads
/// what it needs from the parse state and releases it before looking the dataset up, since the
/// lookup may call the host.
pub fn dataset_for(res: &crate::lang::runtime::traits::conundrum_input::ArcState,
                   name: &str)
                   -> Option<Arc<RegisteredDataset>> {
    let url = res.read_arc().ui_params.asset_url("dataset", name);
    get_dataset(name, url.as_deref())
}

/// What a component shows when the dataset it names isn't there.
pub fn missing_dataset_message(res: &crate::lang::runtime::traits::conundrum_input::ArcState, name: &str) -> String {
    missing_dataset_text(res.read_arc().ui_params.asset_url("dataset", name).is_some(), name)
}

pub(crate) fn missing_dataset_text(has_library: bool, name: &str) -> String {
    if has_library {
        return format!("There's no dataset with the id `{}`. Check its id in Assets → Data.", name);
    }
    let known = registered_dataset_names();
    if known.is_empty() {
        format!("There's no dataset named `{}`. Add `{}.csv` next to the note, or import it in Fluster.", name, name)
    } else {
        format!("There's no dataset named `{}`. Datasets: {}.", name, known.join(", "))
    }
}

/// Fetches on a thread of its own and waits for it. Renders run on rayon threads, and a rayon
/// thread that waits for another pool (Polars parses on its own) runs queued render jobs in the
/// meantime. One of those can be a plot waiting for this very fetch, nested on this thread's
/// stack, so the fetch could never finish. A plain thread waiting on a join runs nothing else.
#[cfg(not(target_arch = "wasm32"))]
fn fetch_off_the_render_threads(provider: Arc<dyn crate::ecosystem::datasets::dataset_provider::DatasetProvider>,
                                name: &str,
                                url: &str)
                                -> Option<Arc<RegisteredDataset>> {
    let (name_owned, url_owned) = (name.to_string(), url.to_string());
    let spawned = std::thread::Builder::new().name("conundrum-dataset-fetch".to_string())
                                             .spawn(move || fetch(provider, &name_owned, &url_owned));
    match spawned {
        Ok(handle) => handle.join().unwrap_or_else(|_| {
                                       log::warn!("Reading the dataset `{}` failed unexpectedly.", name);
                                       None
                                   }),
        Err(error) => {
            log::warn!("Couldn't start reading the dataset `{}`: {}", name, error);
            None
        }
    }
}

/// Asks the provider, with no lock held, and reads what it gives.
#[cfg(not(target_arch = "wasm32"))]
fn fetch(provider: Arc<dyn crate::ecosystem::datasets::dataset_provider::DatasetProvider>,
         name: &str,
         url: &str)
         -> Option<Arc<RegisteredDataset>> {
    let source = match provider.dataset(url.to_string()) {
        Ok(Some(source)) => source,
        Ok(None) => return None,
        Err(error) => {
            log::warn!("Couldn't get the dataset `{}`: {}", name, error);
            return None;
        }
    };
    match Dataset::from_bytes(name, &source.bytes, source.delimiter_byte(), source.has_header, None) {
        Ok(dataset) => {
            let mut hasher = DefaultHasher::new();
            source.version.hash(&mut hasher);
            Some(Arc::new(RegisteredDataset { dataset,
                                              fingerprint: hasher.finish() }))
        }
        Err(error) => {
            log::warn!("Couldn't read the dataset `{}`: {}", name, error);
            None
        }
    }
}

/// Tests that set the provider or change the cache run one at a time.
#[cfg(test)]
pub(crate) static DATASET_TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
pub(crate) fn reset_cache_for_tests() {
    let mut registry = REGISTRY.lock();
    registry.cached.clear();
    registry.cached_bytes = 0;
    registry.budget = DATASET_CACHE_BUDGET_BYTES;
    registry.in_flight.clear();
}

#[cfg(test)]
pub(crate) fn set_dataset_cache_budget_for_tests(bytes: usize) {
    REGISTRY.lock().budget = bytes;
}

#[cfg(test)]
pub(crate) fn clear_provider_for_tests() {
    crate::ecosystem::datasets::dataset_provider::clear_provider();
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::{
        collections::HashMap,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        thread,
        time::Duration,
    };

    use parking_lot::Mutex;

    use super::*;
    use crate::ecosystem::datasets::dataset_provider::{
        DatasetProvider, DatasetProviderError, DatasetSource, set_dataset_provider,
    };

    /// A host that serves datasets from memory, counting calls, optionally slowly.
    pub(crate) struct FakeProvider {
        pub sources: Mutex<HashMap<String, DatasetSource>>,
        pub calls: AtomicUsize,
        pub delay: Duration,
        pub fails: bool,
    }

    impl FakeProvider {
        pub fn new(delay: Duration) -> Arc<FakeProvider> {
            Arc::new(FakeProvider { sources: Mutex::new(HashMap::new()),
                                    calls: AtomicUsize::new(0),
                                    delay,
                                    fails: false })
        }

        pub fn put(&self, name: &str, csv: &str, version: &str) {
            self.sources.lock().insert(url(name),
                                       DatasetSource { bytes: csv.as_bytes().to_vec(),
                                                       delimiter: ",".to_string(),
                                                       has_header: true,
                                                       version: version.to_string() });
        }

        pub fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl DatasetProvider for FakeProvider {
        fn dataset(&self, url: String) -> Result<Option<DatasetSource>, DatasetProviderError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if !self.delay.is_zero() {
                thread::sleep(self.delay);
            }
            if self.fails {
                return Err(DatasetProviderError::Failed { message: "disk on fire".to_string() });
            }
            Ok(self.sources.lock().get(&url).cloned())
        }
    }

    pub(crate) fn url(name: &str) -> String {
        format!("fluster-asset://dataset/{}", name)
    }

    /// Runs `body` with `provider` installed and an empty cache; tests that use the provider run
    /// one at a time.
    pub(crate) fn with_provider(provider: Arc<FakeProvider>, body: impl FnOnce()) {
        let _guard = DATASET_TEST_LOCK.lock();
        reset_cache_for_tests();
        set_dataset_provider(provider);
        body();
        clear_provider_for_tests();
        reset_cache_for_tests();
    }

}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashMap,
        sync::{Arc, atomic::AtomicUsize},
        thread,
        time::{Duration, Instant},
    };

    use parking_lot::Mutex;

    use super::{test_support::*, *};

    fn get(name: &str) -> Option<Arc<RegisteredDataset>> {
        get_dataset(name, Some(&url(name)))
    }

    #[test]
    fn registers_and_finds_datasets_by_name() {
        register_dataset_csv("Registry_Test".to_string(), "a,b\n1,2\n".to_string()).unwrap();
        let found = get_dataset("registry_test", None).expect("Finds it ignoring case");
        assert_eq!(found.dataset.column("b").unwrap().numbers(), vec![2.0]);
        let before = found.fingerprint;
        register_dataset_csv("registry_test".to_string(), "a,b\n1,3\n".to_string()).unwrap();
        assert_ne!(get_dataset("registry_test", None).unwrap().fingerprint, before);
        remove_dataset("registry_test".to_string());
        assert!(get_dataset("registry_test", None).is_none());
    }

    #[test]
    fn asks_the_provider_once_then_caches() {
        let provider = FakeProvider::new(Duration::ZERO);
        provider.put("rp_once", "t,v\n0,1\n", "1");
        with_provider(provider.clone(), || {
            assert!(get("rp_once").is_some());
            assert!(get("RP_Once").is_some());
            assert_eq!(provider.calls(), 1);
        });
    }

    #[test]
    fn pinned_wins_over_provider() {
        let provider = FakeProvider::new(Duration::ZERO);
        provider.put("rp_pinned", "t,v\n0,1\n", "1");
        with_provider(provider.clone(), || {
            register_dataset_csv("rp_pinned".to_string(), "x\n9\n".to_string()).unwrap();
            let found = get("rp_pinned").unwrap();
            assert!(found.dataset.column("x").is_some());
            assert_eq!(provider.calls(), 0);
            remove_dataset("rp_pinned".to_string());
        });
    }

    #[test]
    fn no_url_never_asks_the_provider() {
        let provider = FakeProvider::new(Duration::ZERO);
        provider.put("rp_nourl", "t\n0\n", "1");
        with_provider(provider.clone(), || {
            assert!(get_dataset("rp_nourl", None).is_none());
            assert_eq!(provider.calls(), 0);
        });
    }

    #[test]
    fn evicts_least_recently_used_over_budget() {
        let provider = FakeProvider::new(Duration::ZERO);
        let csv = format!("v\n{}", "123456789\n".repeat(20));
        for name in ["rp_a", "rp_b", "rp_c"] {
            provider.put(name, &csv, "1");
        }
        with_provider(provider.clone(), || {
            let size = get("rp_a").unwrap().dataset.estimated_bytes();
            set_dataset_cache_budget_for_tests(size * 2 + size / 2);
            get("rp_b");
            get("rp_a");
            get("rp_c");
            assert_eq!(provider.calls(), 3);
            get("rp_a");
            assert_eq!(provider.calls(), 3, "a was used recently, so it stays");
            get("rp_b");
            assert_eq!(provider.calls(), 4, "b was least recently used, so it was dropped");
        });
    }

    #[test]
    fn invalidate_drops_cached_and_forces_refetch() {
        let provider = FakeProvider::new(Duration::ZERO);
        provider.put("rp_inv", "t\n0\n", "1");
        with_provider(provider.clone(), || {
            assert!(get("rp_inv").is_some());
            provider.sources.lock().clear();
            assert!(get("rp_inv").is_some(), "Still cached");
            invalidate_dataset("rp_inv".to_string());
            assert!(get("rp_inv").is_none());
        });
    }

    #[test]
    fn stale_fetch_does_not_survive_invalidate() {
        let provider = FakeProvider::new(Duration::from_millis(200));
        provider.put("rp_stale", "t\n1\n", "v1");
        with_provider(provider.clone(), || {
            let fetch = thread::spawn(|| get("rp_stale"));
            thread::sleep(Duration::from_millis(50));
            provider.put("rp_stale", "t\n2\n", "v2");
            invalidate_dataset("rp_stale".to_string());
            fetch.join().unwrap();
            let now = get("rp_stale").unwrap();
            assert_eq!(now.dataset.column("t").unwrap().values, vec!["2"]);
        });
    }

    #[test]
    fn concurrent_misses_make_one_call() {
        let provider = FakeProvider::new(Duration::from_millis(100));
        provider.put("rp_flight", "t\n0\n", "1");
        with_provider(provider.clone(), || {
            let threads: Vec<_> = (0..5).map(|_| thread::spawn(|| get("rp_flight"))).collect();
            for t in threads {
                assert!(t.join().unwrap().is_some());
            }
            assert_eq!(provider.calls(), 1);
        });
    }

    #[test]
    fn many_concurrent_renders_finish() {
        let provider = FakeProvider::new(Duration::from_millis(20));
        let names: Vec<String> = (0..10).map(|i| format!("rp_many_{}", i)).collect();
        for name in &names {
            provider.put(name, "t,v\n0,1\n1,2\n", "1");
        }
        with_provider(provider.clone(), || {
            let start = Instant::now();
            let threads: Vec<_> = (0..32).map(|_| {
                                             let names = names.clone();
                                             thread::spawn(move || {
                                                 for name in &names {
                                                     assert!(get(name).is_some());
                                                 }
                                             })
                                         })
                                         .collect();
            for t in threads {
                t.join().unwrap();
            }
            assert!(start.elapsed() < Duration::from_secs(10), "Took {:?}", start.elapsed());
        });
    }

    #[test]
    fn provider_error_is_none() {
        let provider = Arc::new(FakeProvider { sources: Mutex::new(HashMap::new()),
                                               calls: AtomicUsize::new(0),
                                               delay: Duration::ZERO,
                                               fails: true });
        with_provider(provider, || {
            assert!(get("rp_error").is_none());
        });
    }
}
