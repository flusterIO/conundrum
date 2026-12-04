//! The Rhai runtime shared by every `<Logic>` block and plot in one document.
//!
//! Parsing registers each block's source; rendering compiles every block's function definitions
//! into one library, so a function defined in any block is available everywhere in the note
//! (hoisted). Each block then runs on its own with a fresh scope, which keeps evaluation
//! independent of render order (the HTML renderer runs elements in parallel).

use std::{
    collections::{HashMap, hash_map::DefaultHasher},
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};

use parking_lot::Mutex;
use rhai::{AST, Array, Dynamic, Engine, FLOAT, INT, Scope};

use crate::parsers::conundrum::rhai::rhai_value_format::format_dynamic;

/// The most operations one evaluation may run, so a runaway loop can't hang the editor.
const MAX_OPERATIONS: u64 = 2_000_000;

/// What running a `<Logic>` block produced.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogicOutcome {
    /// Everything the block printed (`print` and `debug`), in order.
    pub printed: Vec<String>,
    /// The block's final value, formatted. `None` when it ends in a statement or `()`.
    pub value: Option<String>,
    /// A compile or runtime error, formatted with its position.
    pub error: Option<String>,
}

impl LogicOutcome {
    fn error(message: String) -> Self {
        LogicOutcome { error: Some(message),
                       ..Default::default() }
    }
}

#[derive(Default)]
struct LogicRuntimeInner {
    /// Every block's source, in the order first seen, without duplicates.
    sources: Vec<String>,
    /// Bumped whenever `sources` changes, invalidating the library and the outcome cache.
    version: u64,
    /// The compiled function library for `version`.
    library: Option<(u64, Arc<AST>)>,
    /// Outcomes by (version, block source) hash.
    outcomes: HashMap<u64, LogicOutcome>,
}

/// Cheap to clone: clones share the same runtime, so nested parse states see one library.
#[derive(Clone, Default)]
pub struct LogicRuntime(Arc<Mutex<LogicRuntimeInner>>);

impl fmt::Debug for LogicRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.0.lock();
        f.debug_struct("LogicRuntime").field("blocks", &inner.sources.len()).finish()
    }
}

impl LogicRuntime {
    /// Records a block's source so its functions join the document's library.
    pub fn register_source(&self, source: &str) {
        let mut inner = self.0.lock();
        if !inner.sources.iter().any(|s| s == source) {
            inner.sources.push(source.to_string());
            inner.version += 1;
        }
    }

    /// Adds another runtime's blocks to this one (for state parsed separately and merged in).
    pub fn absorb(&self, other: &LogicRuntime) {
        if Arc::ptr_eq(&self.0, &other.0) {
            return;
        }
        let sources = other.0.lock().sources.clone();
        for source in sources {
            self.register_source(&source);
        }
    }

    /// Runs a block and returns what it produced. Cached per document version.
    pub fn evaluate(&self, source: &str) -> LogicOutcome {
        let library = self.library();
        let key = {
            let inner = self.0.lock();
            hash_key(inner.version, source)
        };
        if let Some(cached) = self.0.lock().outcomes.get(&key) {
            return cached.clone();
        }

        let printed: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let engine = build_engine(Some(Arc::clone(&printed)));
        let outcome = match engine.compile(source) {
            Err(e) => LogicOutcome::error(format!("Couldn't read this Rhai code: {}", e)),
            Ok(ast) => {
                // The library supplies every note-level function; the block's own definitions
                // (merged last) win over anything with the same signature.
                let merged = library.merge(&ast);
                let mut scope = Scope::new();
                match engine.eval_ast_with_scope::<Dynamic>(&mut scope, &merged) {
                    Ok(value) => LogicOutcome { printed: printed.lock().clone(),
                                                value: format_dynamic(&value),
                                                error: None },
                    Err(e) => LogicOutcome { printed: printed.lock().clone(),
                                             value: None,
                                             error: Some(format!("{}", e)) },
                }
            }
        };

        self.0.lock().outcomes.insert(key, outcome.clone());
        outcome
    }

    /// Compiles `functions` (Rhai `fn` definitions, e.g. generated from arrow functions) together
    /// with the document's library, for calling with `call`.
    pub fn compile_with_library(&self, functions: &str) -> Result<CompiledFunctions, String> {
        let library = self.library();
        let engine = build_engine(None);
        let ast = engine.compile(functions).map_err(|e| format!("Couldn't read this function: {}", e))?;
        Ok(CompiledFunctions { engine,
                               ast: library.merge(&ast) })
    }

    /// The document's function library: every `fn` from every block that compiles.
    fn library(&self) -> Arc<AST> {
        let (version, sources) = {
            let inner = self.0.lock();
            if let Some((v, lib)) = &inner.library {
                if *v == inner.version {
                    return Arc::clone(lib);
                }
            }
            (inner.version, inner.sources.clone())
        };

        let engine = build_engine(None);
        let mut library = AST::empty();
        for source in &sources {
            // Blocks that don't compile contribute nothing; they show their own error.
            if let Ok(ast) = engine.compile(source) {
                library = library.merge(&ast.clone_functions_only());
            }
        }
        let library = Arc::new(library);
        self.0.lock().library = Some((version, Arc::clone(&library)));
        library
    }
}

/// Functions compiled against a document's library, ready to call many times (plot sampling).
pub struct CompiledFunctions {
    engine: Engine,
    ast: AST,
}

impl CompiledFunctions {
    /// Calls a one-argument function with a float and returns a float (NaN on any failure).
    pub fn call_f64(&self, name: &str, x: f64) -> f64 {
        let mut scope = Scope::new();
        match self.engine.call_fn::<Dynamic>(&mut scope, &self.ast, name, (x as FLOAT,)) {
            Ok(value) => dynamic_to_f64(&value),
            Err(_) => f64::NAN,
        }
    }

    /// Like `call_f64`, but reports the error, for surfacing the first failure to the user.
    pub fn try_call_f64(&self, name: &str, x: f64) -> Result<f64, String> {
        let mut scope = Scope::new();
        self.engine
            .call_fn::<Dynamic>(&mut scope, &self.ast, name, (x as FLOAT,))
            .map(|value| dynamic_to_f64(&value))
            .map_err(|e| format!("{}", e))
    }
}

/// A number from a Rhai value, or NaN if it isn't one.
pub fn dynamic_to_f64(value: &Dynamic) -> f64 {
    if let Ok(f) = value.as_float() {
        f as f64
    } else if let Ok(i) = value.as_int() {
        i as f64
    } else {
        f64::NAN
    }
}

fn hash_key(version: u64, source: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    version.hash(&mut hasher);
    source.hash(&mut hasher);
    hasher.finish()
}

/// An engine with safety limits and Conundrum's helper functions. `printed` collects
/// `print`/`debug` output; without it, output is discarded.
pub fn build_engine(printed: Option<Arc<Mutex<Vec<String>>>>) -> Engine {
    let mut engine = Engine::new();
    engine.set_max_operations(MAX_OPERATIONS);
    engine.set_max_call_levels(64);
    engine.set_max_expr_depths(64, 32);
    engine.set_max_string_size(1_000_000);
    engine.set_max_array_size(100_000);
    engine.set_max_map_size(10_000);
    engine.disable_symbol("eval");

    match printed {
        Some(printed) => {
            let for_print = Arc::clone(&printed);
            engine.on_print(move |s| for_print.lock().push(s.to_string()));
            let for_debug = Arc::clone(&printed);
            engine.on_debug(move |s, _source, _pos| for_debug.lock().push(s.to_string()));
        }
        None => {
            engine.on_print(|_| {});
            engine.on_debug(|_, _, _| {});
        }
    }

    register_helpers(&mut engine);
    engine
}

/// The first pieces of a numpy-like API. A fuller array package comes in a later pass.
fn register_helpers(engine: &mut Engine) {
    engine.register_fn("linspace", |start: FLOAT, end: FLOAT, count: INT| -> Array {
        let n = count.max(0) as usize;
        match n {
            0 => Array::new(),
            1 => vec![Dynamic::from_float(start)],
            _ => {
                let step = (end - start) / ((n - 1) as FLOAT);
                (0..n).map(|i| Dynamic::from_float(start + step * i as FLOAT)).collect()
            }
        }
    });
    engine.register_fn("sum", |values: Array| -> FLOAT {
        values.iter().map(|v| dynamic_to_f64(v) as FLOAT).sum()
    });
    engine.register_fn("mean", |values: Array| -> FLOAT {
        if values.is_empty() {
            return FLOAT::NAN;
        }
        let total: FLOAT = values.iter().map(|v| dynamic_to_f64(v) as FLOAT).sum();
        total / values.len() as FLOAT
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_the_last_value() {
        let runtime = LogicRuntime::default();
        runtime.register_source("1 + 2");
        let outcome = runtime.evaluate("1 + 2");
        assert_eq!(outcome.value.as_deref(), Some("3"));
        assert!(outcome.error.is_none());
    }

    #[test]
    fn shares_functions_between_blocks_in_both_directions() {
        let runtime = LogicRuntime::default();
        let first = "double(21)";
        let second = "fn double(x) { x * 2 }";
        runtime.register_source(first);
        runtime.register_source(second);
        assert_eq!(runtime.evaluate(first).value.as_deref(), Some("42"));
    }

    #[test]
    fn collects_printed_output() {
        let runtime = LogicRuntime::default();
        let source = "print(\"a\"); print(1 + 1); 3";
        runtime.register_source(source);
        let outcome = runtime.evaluate(source);
        assert_eq!(outcome.printed, vec!["a".to_string(), "2".to_string()]);
        assert_eq!(outcome.value.as_deref(), Some("3"));
    }

    #[test]
    fn stops_runaway_loops() {
        let runtime = LogicRuntime::default();
        let source = "loop { }";
        runtime.register_source(source);
        assert!(runtime.evaluate(source).error.is_some());
    }

    #[test]
    fn calls_arrow_functions_with_the_library() {
        let runtime = LogicRuntime::default();
        runtime.register_source("fn square(x) { x * x }");
        let compiled = runtime.compile_with_library("fn __f(x) { square(x) + 1.0 }")
                              .expect("Compiles the plot function");
        assert_eq!(compiled.call_f64("__f", 3.0), 10.0);
    }
}
