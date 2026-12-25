//! Things from the host's library that notes refer to by name (datasets, arrays), kept so that a
//! compile doesn't read them again.
//!
//! Two kinds:
//!
//! - **Pinned**: registered by the host before compiling. Never dropped.
//! - **Cached**: fetched while compiling and kept under a byte budget, least recently used dropped
//!   first.
//!
//! No lock is held during a fetch: components render in parallel, and a lock held across a slow
//! call would stall every other render. Names ignore case.

use std::{collections::HashMap, sync::Arc};

use parking_lot::{Condvar, Mutex};

/// What a fetch found: `None` when the host has nothing with that name.
pub(crate) type Found<V> = Result<Option<V>, String>;

struct Cached<V> {
    value: V,
    bytes: usize,
    last_used: u64,
}

/// A fetch that others asking for the same thing wait on.
struct Flight<V> {
    generation: u64,
    result: Mutex<Option<Found<V>>>,
    done: Condvar,
}

impl<V: Clone> Flight<V> {
    fn wait(&self) -> Found<V> {
        let mut result = self.result.lock();
        loop {
            if let Some(found) = result.as_ref() {
                return found.clone();
            }
            self.done.wait(&mut result);
        }
    }

    fn finish(&self, found: Found<V>) {
        *self.result.lock() = Some(found);
        self.done.notify_all();
    }
}

struct Entries<V> {
    pinned: HashMap<String, V>,
    cached: HashMap<String, Cached<V>>,
    cached_bytes: usize,
    budget: usize,
    clock: u64,
    generations: HashMap<String, u64>,
    in_flight: HashMap<String, Arc<Flight<V>>>,
}

impl<V> Entries<V> {
    fn generation(&self, key: &str) -> u64 {
        self.generations.get(key).copied().unwrap_or(0)
    }

    fn remove_cached(&mut self, key: &str) {
        if let Some(old) = self.cached.remove(key) {
            self.cached_bytes -= old.bytes;
        }
    }

    /// Gives the names of what was dropped to make room.
    fn insert_cached(&mut self, key: String, value: V, bytes: usize) -> Vec<String> {
        let mut dropped = Vec::new();
        self.remove_cached(&key);
        if bytes > self.budget {
            return dropped;
        }
        while self.cached_bytes + bytes > self.budget {
            let Some(oldest) = self.cached.iter().min_by_key(|(_, c)| c.last_used).map(|(k, _)| k.clone()) else {
                break;
            };
            self.remove_cached(&oldest);
            dropped.push(oldest);
        }
        self.clock += 1;
        self.cached_bytes += bytes;
        self.cached.insert(key, Cached { value,
                                         bytes,
                                         last_used: self.clock });
        dropped
    }
}

pub(crate) struct LibraryCache<V> {
    entries: Mutex<Entries<V>>,
    size: fn(&V) -> usize,
    on_drop: fn(&str),
}

fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

impl<V: Clone + Send + 'static> LibraryCache<V> {
    /// `size` says roughly how much memory something takes. `on_drop` is called with the name, in
    /// lowercase, of anything that was changed or dropped, while no lock is held.
    pub fn new(budget: usize, size: fn(&V) -> usize, on_drop: fn(&str)) -> LibraryCache<V> {
        LibraryCache { entries: Mutex::new(Entries { pinned: HashMap::new(),
                                                     cached: HashMap::new(),
                                                     cached_bytes: 0,
                                                     budget,
                                                     clock: 0,
                                                     generations: HashMap::new(),
                                                     in_flight: HashMap::new() }),
                       size,
                       on_drop }
    }

    pub fn pin(&self, name: &str, value: V) {
        self.entries.lock().pinned.insert(key(name), value);
        (self.on_drop)(&key(name));
    }

    pub fn unpin(&self, name: &str) {
        self.entries.lock().pinned.remove(&key(name));
    }

    /// Drops something from the cache because the host changed it. A fetch already under way when
    /// this is called isn't kept.
    pub fn invalidate(&self, name: &str) {
        let key = key(name);
        {
            let mut entries = self.entries.lock();
            entries.remove_cached(&key);
            *entries.generations.entry(key.clone()).or_insert(0) += 1;
        }
        (self.on_drop)(&key);
    }

    /// Everything pinned or cached.
    pub fn values(&self) -> Vec<V> {
        let entries = self.entries.lock();
        entries.pinned.values().chain(entries.cached.values().map(|c| &c.value)).cloned().collect()
    }

    /// What has this name: pinned, else cached, else what `fetch` gives, which is then cached.
    /// Only one fetch of a name runs at a time. Failures aren't kept.
    pub fn get(&self, name: &str, fetch: Option<impl FnOnce() -> Found<V> + Send + 'static>) -> Found<V> {
        let key = key(name);
        let (flight, generation, fetch) = {
            let mut entries = self.entries.lock();
            if let Some(pinned) = entries.pinned.get(&key) {
                return Ok(Some(pinned.clone()));
            }
            entries.clock += 1;
            let now = entries.clock;
            if let Some(cached) = entries.cached.get_mut(&key) {
                cached.last_used = now;
                return Ok(Some(cached.value.clone()));
            }
            let Some(fetch) = fetch else { return Ok(None) };
            let generation = entries.generation(&key);
            if let Some(flight) = entries.in_flight.get(&key).filter(|f| f.generation == generation).cloned() {
                drop(entries);
                return flight.wait();
            }
            let flight = Arc::new(Flight { generation,
                                           result: Mutex::new(None),
                                           done: Condvar::new() });
            entries.in_flight.insert(key.clone(), flight.clone());
            (flight, generation, fetch)
        };
        let found = off_the_render_threads(name, fetch);
        let mut dropped = Vec::new();
        {
            let mut entries = self.entries.lock();
            if entries.in_flight.get(&key).is_some_and(|f| Arc::ptr_eq(f, &flight)) {
                entries.in_flight.remove(&key);
            }
            if let Ok(Some(value)) = &found {
                if entries.generation(&key) == generation {
                    let bytes = (self.size)(value);
                    dropped = entries.insert_cached(key, value.clone(), bytes);
                }
            }
        }
        flight.finish(found.clone());
        dropped.iter().for_each(|name| (self.on_drop)(name));
        found
    }

    #[cfg(test)]
    pub fn reset(&self, budget: usize) {
        let mut entries = self.entries.lock();
        entries.cached.clear();
        entries.cached_bytes = 0;
        entries.budget = budget;
        entries.in_flight.clear();
    }

    #[cfg(test)]
    pub fn set_budget(&self, budget: usize) {
        self.entries.lock().budget = budget;
    }
}

/// Fetches on a thread of its own and waits for it. Renders run on rayon threads, and a rayon
/// thread that waits for another pool (Polars parses on its own) runs queued render jobs in the
/// meantime. One of those can be a plot waiting for this very fetch, nested on this thread's
/// stack, so the fetch could never finish. A plain thread waiting on a join runs nothing else.
fn off_the_render_threads<V: Send + 'static>(name: &str, fetch: impl FnOnce() -> Found<V> + Send + 'static) -> Found<V> {
    std::thread::Builder::new().name("conundrum-library-fetch".to_string())
                               .spawn(fetch)
                               .map_err(|error| format!("Couldn't start reading `{name}`: {error}"))?
                               .join()
                               .unwrap_or_else(|_| Err(format!("Reading `{name}` failed unexpectedly.")))
}
