//! What a note's `<Logic>` cells leave behind: each cell's output and the variables after it, kept
//! in a process-wide cache so that editing a note doesn't rerun the cells above the edit.
//!
//! The key of an entry covers everything the result depends on: the cell's code, every cell above
//! it, and the note's functions. Rhai has no clock, random numbers or files here, so the same key
//! always means the same result, except for what a cell reads from outside the note (an imported
//! module or a dataset). Each entry records those reads, and is used only while they're unchanged.
//! Anything new that a cell can read from outside the note must be recorded too.

use std::{
    collections::{HashMap, HashSet, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::{
        Arc, LazyLock,
        atomic::{AtomicU64, Ordering},
    },
};

use parking_lot::Mutex;
use rhai::{Array, Dynamic, FnPtr, ImmutableString, Map, Scope};

use crate::{ecosystem::modules::module_session::Reads, parsers::conundrum::rhai::logic_runtime::LogicOutcome};

/// How much memory saved variables and outputs may take, for all notes together.
pub const LOGIC_CACHE_BUDGET_BYTES: usize = 64 * 1024 * 1024;

/// 128 bits, because two different cells with one key would silently show the wrong result.
pub(super) type StateKey = u128;

/// The key that follows `previous`, after `text`. `kind` separates keys made for different uses.
pub(super) fn next_key(previous: StateKey, kind: &str, text: &str) -> StateKey {
    let half = |seed: u8| {
        let mut hasher = DefaultHasher::new();
        (seed, previous, kind, text).hash(&mut hasher);
        hasher.finish()
    };
    (u128::from(half(0)) << 64) | u128::from(half(1))
}

/// The variables after a cell, safe to copy and continue from.
pub(super) struct SavedState {
    pub scope: Scope<'static>,
    /// What the cells that made them read from outside the note.
    pub reads: Arc<Reads>,
    bytes: usize,
}

impl SavedState {
    pub fn new(scope: Scope<'static>, reads: Arc<Reads>) -> SavedState {
        let bytes = scope.iter_raw().map(|(name, _, value)| name.len() + estimated_bytes(value)).sum();
        SavedState { scope, reads, bytes }
    }
}

#[derive(Clone)]
pub(super) struct CellResult {
    pub outcome: LogicOutcome,
    /// `None` when the variables can't be copied safely (see [`tidy`]).
    pub state: Option<Arc<SavedState>>,
    /// What this cell and the ones above it read from outside the note. The result only holds
    /// while all of it is unchanged.
    pub reads: Arc<Reads>,
}

impl CellResult {
    fn bytes(&self) -> usize {
        let text = |s: &Option<String>| s.as_ref().map_or(0, String::len);
        let o = &self.outcome;
        128 + o.printed.iter().map(|line| line.len() + 24).sum::<usize>()
        + text(&o.value)
        + text(&o.value_latex)
        + text(&o.value_conundrum)
        + text(&o.value_table)
        + text(&o.value_code)
        + text(&o.error)
        + self.state.as_ref().map_or(0, |s| s.bytes)
    }
}

struct Entry {
    result: CellResult,
    bytes: usize,
    last_used: u64,
}

#[derive(Default)]
struct Entries {
    by_key: HashMap<StateKey, Entry>,
    bytes: usize,
    clock: u64,
}

pub struct StateCache {
    entries: Mutex<Entries>,
    budget: usize,
    /// How many cells have run, for tests.
    pub(super) runs: AtomicU64,
}

static SHARED: LazyLock<Arc<StateCache>> = LazyLock::new(|| Arc::new(StateCache::new(LOGIC_CACHE_BUDGET_BYTES)));

/// Forgets every saved result, so the next compile runs every cell.
pub fn clear_logic_cache() {
    *SHARED.entries.lock() = Entries::default();
}

/// Forgets the results that read an array the array cache no longer holds. They'd keep it in memory,
/// where nothing counts it.
pub(crate) fn forget_array(name: &str) {
    SHARED.forget_array(name);
}

impl StateCache {
    pub fn new(budget: usize) -> StateCache {
        StateCache { entries: Mutex::new(Entries::default()),
                     budget,
                     runs: AtomicU64::new(0) }
    }

    /// The cache every note uses.
    pub fn shared() -> Arc<StateCache> {
        Arc::clone(&SHARED)
    }

    fn forget_array(&self, name: &str) {
        let mut entries = self.entries.lock();
        let Entries { by_key, bytes, .. } = &mut *entries;
        by_key.retain(|_, entry| {
                  let keeps = !entry.result.reads.has_array(name);
                  if !keeps {
                      *bytes -= entry.bytes;
                  }
                  keeps
              });
    }

    #[cfg(test)]
    pub(super) fn reads_array(&self, name: &str) -> bool {
        self.entries.lock().by_key.values().any(|entry| entry.result.reads.has_array(name))
    }

    pub(super) fn count_run(&self) {
        self.runs.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn get(&self, key: StateKey) -> Option<CellResult> {
        let mut entries = self.entries.lock();
        entries.clock += 1;
        let now = entries.clock;
        let entry = entries.by_key.get_mut(&key)?;
        entry.last_used = now;
        Some(entry.result.clone())
    }

    pub(super) fn insert(&self, key: StateKey, result: CellResult) {
        let bytes = result.bytes();
        if bytes > self.budget {
            return;
        }
        let mut entries = self.entries.lock();
        if let Some(old) = entries.by_key.remove(&key) {
            entries.bytes -= old.bytes;
        }
        while entries.bytes + bytes > self.budget {
            let Some(oldest) = entries.by_key.iter().min_by_key(|(_, e)| e.last_used).map(|(k, _)| *k) else {
                break;
            };
            if let Some(old) = entries.by_key.remove(&oldest) {
                entries.bytes -= old.bytes;
            }
        }
        entries.clock += 1;
        let last_used = entries.clock;
        entries.bytes += bytes;
        entries.by_key.insert(key, Entry { result, bytes, last_used });
    }
}

/// Makes variables safe to copy: one entry per name, and nothing shared between entries.
///
/// Rhai turns a variable into a shared one as soon as a closure reads it (`x.map(|v| v * a)`
/// shares `a`), and copies of a shared value are the same value. Once no closure holds it, sharing
/// can't be observed, so it becomes an ordinary value again. While one still does (a closure kept
/// in a variable), the scope comes back unchanged as `Err`: it can't be copied, since a cell
/// running on the copy would change the original.
pub(super) fn tidy(scope: Scope<'static>) -> Result<Scope<'static>, Scope<'static>> {
    let mut seen = HashSet::new();
    let mut kept: Vec<(&str, bool, &Dynamic)> = Vec::new();
    // The newest entry with a name is the one in use. `iter_raw` goes from newest to oldest, unlike
    // `iter`.
    for entry in scope.iter_raw() {
        if seen.insert(entry.0) {
            kept.push(entry);
        }
    }
    if kept.iter().any(|(_, _, value)| shares_inside(value)) {
        return Err(scope);
    }
    let mut tidied = Scope::new();
    for (name, constant, value) in kept.into_iter().rev() {
        let value = value.flatten_clone();
        if constant {
            tidied.push_constant_dynamic(name, value);
        } else {
            tidied.push_dynamic(name, value);
        }
    }
    Ok(tidied)
}

/// Whether anything inside `value` (not `value` itself) is shared.
fn shares_inside(value: &Dynamic) -> bool {
    let shares = |inner: &Dynamic| inner.is_shared() || shares_inside(inner);
    if let Some(array) = value.read_lock::<Array>() {
        return array.iter().any(shares);
    }
    if let Some(map) = value.read_lock::<Map>() {
        return map.values().any(shares);
    }
    if let Some(function) = value.read_lock::<FnPtr>() {
        return function.iter_curry().any(shares);
    }
    false
}

/// Roughly how much memory a value takes.
fn estimated_bytes(value: &Dynamic) -> usize {
    const VALUE: usize = 16;
    if let Some(array) = value.read_lock::<Array>() {
        return VALUE + array.iter().map(estimated_bytes).sum::<usize>();
    }
    if let Some(map) = value.read_lock::<Map>() {
        return VALUE + map.iter().map(|(k, v)| 32 + k.len() + estimated_bytes(v)).sum::<usize>();
    }
    if let Some(text) = value.read_lock::<ImmutableString>() {
        return VALUE + text.len();
    }
    if value.is_int() || value.is_float() || value.is_bool() || value.is_char() || value.is_unit() {
        return VALUE;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::ecosystem::modules::builtin::table::{Table, TableColumn};
        if let Some(table) = value.read_lock::<Table>() {
            return VALUE + table.bytes();
        }
        if let Some(column) = value.read_lock::<TableColumn>() {
            return VALUE + column.bytes();
        }
    }
    if let Some(matrix) = value.read_lock::<crate::ecosystem::modules::builtin::linear_algebra::Matrix>() {
        return VALUE + matrix.bytes();
    }
    if let Some(array) = value.read_lock::<crate::ecosystem::arrays::nd_array::NdArray>() {
        return VALUE + array.bytes();
    }
    // Symbolic expressions and functions, which don't report their size.
    1024
}
