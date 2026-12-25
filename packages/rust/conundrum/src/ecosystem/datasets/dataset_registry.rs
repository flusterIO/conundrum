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
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, LazyLock},
};

#[cfg(test)]
use parking_lot::Mutex;

use crate::ecosystem::{
    datasets::dataset::{Dataset, DatasetError},
    library_cache::{Found, LibraryCache},
};

/// How much memory cached datasets may take.
pub const DATASET_CACHE_BUDGET_BYTES: usize = 64 * 1024 * 1024;

/// A dataset, with a fingerprint of its contents so cached plot data can tell when it changed.
pub struct RegisteredDataset {
    pub dataset: Dataset,
    pub fingerprint: u64,
}

static REGISTRY: LazyLock<LibraryCache<Arc<RegisteredDataset>>> =
    LazyLock::new(|| LibraryCache::new(DATASET_CACHE_BUDGET_BYTES, |d| d.dataset.estimated_bytes(), |_| {}));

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
    let name = dataset.name.clone();
    REGISTRY.pin(&name,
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
    REGISTRY.unpin(&name);
}

/// Drops a dataset from the cache because the host changed or removed it, so the next render asks
/// the provider again. A fetch already under way when this is called isn't cached.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn invalidate_dataset(name: String) {
    REGISTRY.invalidate(&name);
}

/// The names of every registered or cached dataset.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn registered_dataset_names() -> Vec<String> {
    let mut names: Vec<String> = REGISTRY.values().iter().map(|d| d.dataset.name.clone()).collect();
    names.sort();
    names.dedup();
    names
}

/// A dataset by name, ignoring case: a registered one, else a cached one, else (with a `url` and
/// a provider) the host's, which is then cached.
pub fn get_dataset(name: &str, url: Option<&str>) -> Option<Arc<RegisteredDataset>> {
    REGISTRY.get(name, fetching(name, url)).unwrap_or_else(|problem| {
                                               log::warn!("{}", problem);
                                               None
                                           })
}

#[cfg(target_arch = "wasm32")]
fn fetching(_: &str, _: Option<&str>) -> Option<fn() -> Found<Arc<RegisteredDataset>>> {
    None
}

/// How to get a dataset from the host, when it has a library and a provider.
#[cfg(not(target_arch = "wasm32"))]
fn fetching(name: &str, url: Option<&str>) -> Option<impl FnOnce() -> Found<Arc<RegisteredDataset>> + Send + 'static> {
    let provider = crate::ecosystem::datasets::dataset_provider::current_provider()?;
    let (name, url) = (name.to_string(), url?.to_string());
    Some(move || Ok(fetch(provider, &name, &url)))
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
    REGISTRY.reset(DATASET_CACHE_BUDGET_BYTES);
}

#[cfg(test)]
pub(crate) fn set_dataset_cache_budget_for_tests(bytes: usize) {
    REGISTRY.set_budget(bytes);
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
