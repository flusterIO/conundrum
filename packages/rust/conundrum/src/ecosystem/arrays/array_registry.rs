//! The arrays notes can load by name. Registered ones (the CLI's `.npy` files) come first, then the
//! host's, through the [`ArrayProvider`](super::array_provider::ArrayProvider).

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    ecosystem::{
        arrays::{nd_array::NdArray, npy::read_npy},
        library_cache::{Found, LibraryCache},
    },
    parsers::conundrum::rhai::logic_state::forget_array,
};

/// How much memory cached arrays may take. The largest array of ordinary numbers a
/// note can use fits. Complex ones take twice as much, so the largest of those are read each time.
pub const ARRAY_CACHE_BUDGET_BYTES: usize = 256 * 1024 * 1024;

static ARRAYS: LazyLock<LibraryCache<NdArray>> =
    LazyLock::new(|| LibraryCache::new(ARRAY_CACHE_BUDGET_BYTES, |a| a.memory(), forget_array));

#[derive(Debug, Error, Serialize, Deserialize, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum ArrayError {
    #[error("{message}")]
    Unreadable { message: String },
}

pub(crate) fn unreadable(message: String) -> ArrayError {
    ArrayError::Unreadable { message }
}

/// Makes a `.npy` file available to notes as `array("<name>")`, replacing any array with that name.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn register_array(name: String, bytes: Vec<u8>) -> Result<(), ArrayError> {
    ARRAYS.pin(&name, read_npy(&bytes).map_err(unreadable)?.in_library());
    Ok(())
}

/// Drops an array from the cache because the host changed or removed it, so the next render asks
/// the provider again.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn invalidate_array(name: String) {
    ARRAYS.invalidate(&name);
}

/// An array by name, ignoring case. `Err` says why one that's there can't be used.
pub fn get_array(name: &str, url: Option<&str>) -> Found<NdArray> {
    ARRAYS.get(name, fetching(name, url))
}

#[cfg(target_arch = "wasm32")]
fn fetching(_: &str, _: Option<&str>) -> Option<fn() -> Found<NdArray>> {
    None
}

/// How to get an array from the host, when it has a library and a provider.
#[cfg(not(target_arch = "wasm32"))]
fn fetching(name: &str, url: Option<&str>) -> Option<impl FnOnce() -> Found<NdArray> + Send + 'static> {
    let provider = crate::ecosystem::arrays::array_provider::current_provider()?;
    let (name, url) = (name.to_string(), url?.to_string());
    Some(move || {
        let source = provider.array(url).map_err(|error| format!("The array `{name}` couldn't be read: {error}"))?;
        source.map(|source| kept(&source.bytes, ARRAY_CACHE_BUDGET_BYTES)).transpose()
    })
}

/// Reads an array for a cache with this budget. One that's too large for it isn't kept there, so
/// whatever else keeps it has to count it.
#[cfg(not(target_arch = "wasm32"))]
fn kept(bytes: &[u8], budget: usize) -> Result<NdArray, String> {
    let array = read_npy(bytes)?;
    Ok(if array.memory() <= budget { array.in_library() } else { array })
}

/// What a note shows when the array it names isn't there.
pub(crate) fn missing_array_text(has_library: bool, name: &str) -> String {
    if cfg!(target_arch = "wasm32") {
        format!("The array `{name}` can't be loaded here. Open this note in Fluster to see it.")
    } else if has_library {
        format!("There's no array with the id `{name}`. Save it from Python with `save_array(values, \"{name}\")`, or import it in Assets → Arrays.")
    } else {
        format!("There's no array named `{name}`. Put `{name}.npy` next to the note, or save it to Fluster from Python and open the note there.")
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::{
        collections::HashMap,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    use parking_lot::Mutex;

    use super::*;
    use crate::ecosystem::arrays::array_provider::{ArrayProvider, ArrayProviderError, ArraySource, set_array_provider};

    /// A host that serves arrays from memory and counts calls.
    #[derive(Default)]
    pub(crate) struct FakeArrays {
        pub files: Mutex<HashMap<String, Vec<u8>>>,
        pub calls: AtomicUsize,
        /// Runs in the middle of each call.
        pub during: Mutex<Option<Box<dyn Fn() + Send>>>,
    }

    impl ArrayProvider for FakeArrays {
        fn array(&self, url: String) -> Result<Option<ArraySource>, ArrayProviderError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let found = self.files.lock().get(&url).cloned();
            if let Some(during) = &*self.during.lock() {
                during();
            }
            Ok(found.map(|bytes| ArraySource { bytes }))
        }
    }

    impl FakeArrays {
        pub fn put(&self, name: &str, bytes: Vec<u8>) {
            self.files.lock().insert(url(name), bytes);
        }

        pub fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    pub(crate) fn url(name: &str) -> String {
        format!("fluster-asset://array/{name}")
    }

    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    pub(crate) fn set_budget(bytes: usize) {
        ARRAYS.set_budget(bytes);
    }

    /// Runs `body` with a host that has these fixtures, under their own names, and an empty cache.
    pub(crate) fn with_arrays(fixtures: &[&str], body: impl FnOnce(&FakeArrays)) {
        let _guard = ONE_AT_A_TIME.lock();
        let host = Arc::new(FakeArrays::default());
        for name in fixtures {
            host.put(name, crate::ecosystem::arrays::npy::tests::fixture(name));
        }
        ARRAYS.reset(ARRAY_CACHE_BUDGET_BYTES);
        set_array_provider(host.clone());
        body(&host);
        ARRAYS.reset(ARRAY_CACHE_BUDGET_BYTES);
    }
}

#[cfg(test)]
mod tests {
    use super::{test_support::*, *};
    use crate::ecosystem::arrays::npy::tests::fixture;

    fn get(name: &str) -> Option<NdArray> {
        get_array(name, Some(&url(name))).unwrap()
    }

    #[test]
    fn asks_the_provider_once() {
        with_arrays(&["cube"], |host| {
            assert_eq!(get("cube").unwrap().shape(), [2, 3, 4]);
            assert_eq!(get("cube").unwrap().bytes(), 64);
            assert_eq!(kept(&fixture("cube"), 100).unwrap().bytes(), 64 + 192);
            assert_eq!(host.calls(), 1);
            assert!(get("nothing").is_none());
            assert!(get_array("cube-2", None).unwrap().is_none());
            assert_eq!(host.calls(), 2);
        });
    }

    #[test]
    fn invalidating_asks_again() {
        with_arrays(&["cube"], |host| {
            get("cube");
            host.put("cube", fixture("scalar"));
            assert_eq!(get("cube").unwrap().len(), 24);
            invalidate_array("Cube".to_string());
            assert_eq!(get("cube").unwrap().len(), 1);
        });
    }

    #[test]
    fn a_fetch_under_way_when_invalidated_isnt_kept() {
        with_arrays(&["cube"], |host| {
            *host.during.lock() = Some(Box::new(|| invalidate_array("cube".to_string())));
            get("cube");
            *host.during.lock() = None;
            get("cube");
            assert_eq!(host.calls(), 2);
        });
    }

    #[test]
    fn drops_the_oldest_past_the_budget() {
        with_arrays(&["fortran", "float64", "v2"], |host| {
            ARRAYS.set_budget(100); // Two of these fit, at 48 bytes each.
            for name in ["fortran", "float64", "fortran", "v2", "fortran"] {
                get(name);
            }
            assert_eq!(host.calls(), 3);
            get("float64");
            assert_eq!(host.calls(), 4);
        });
    }

    #[test]
    fn pinned_arrays_win() {
        with_arrays(&["cube"], |host| {
            register_array("Pinned-Array".to_string(), fixture("scalar")).unwrap();
            assert_eq!(get("pinned-array").unwrap().len(), 1);
            assert_eq!(get_array("PINNED-ARRAY", None).unwrap().unwrap().len(), 1);
            assert_eq!(host.calls(), 0);
            ARRAYS.unpin("pinned-array");
        });
    }

    #[test]
    fn says_why_an_array_cant_be_used() {
        with_arrays(&["object"], |_| {
            let problem = get_array("object", Some(&url("object"))).unwrap_err();
            assert!(problem.contains("numbers"), "{problem}");
            assert!(register_array("bad".to_string(), b"nope".to_vec()).is_err());
        });
    }
}
