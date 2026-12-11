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
    /// LaTeX for the final value when it's a symbolic expression (`cdrm_math::Expr`), so it can
    /// be shown as math. `value` still holds its plain-text form.
    pub value_latex: Option<String>,
    /// Conundrum source when the final value is `cdrm(…)`, rendered as part of the note. `value`
    /// holds the same source as text.
    pub value_conundrum: Option<String>,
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
    /// The variables left by running the first `n` blocks in order, as (version, n, variables).
    variables: Option<(u64, usize, Scope<'static>)>,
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
                    Ok(value) => {
                        let conundrum = value.clone().try_cast::<ConundrumSource>().map(|s| s.0);
                        LogicOutcome { printed: printed.lock().clone(),
                                       value: conundrum.clone().or_else(|| format_dynamic(&value)),
                                       value_latex: value.clone().try_cast::<cdrm_math::Expr>().map(|e| e.latex()),
                                       value_conundrum: conundrum,
                                       error: None }
                    }
                    Err(e) => LogicOutcome { printed: printed.lock().clone(),
                                             value: None,
                                             value_latex: None,
                                             value_conundrum: None,
                                             error: Some(format!("{}", e)) },
                }
            }
        };

        self.0.lock().outcomes.insert(key, outcome.clone());
        outcome
    }

    /// A hash of every block's code, for caching results that depend on the note's functions
    /// (plot data, say): it changes whenever any `Logic` block changes.
    pub fn fingerprint(&self) -> u64 {
        let inner = self.0.lock();
        let mut hasher = DefaultHasher::new();
        inner.sources.hash(&mut hasher);
        hasher.finish()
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

    /// Evaluates a Rhai expression (a component property such as `x={x}`) with every variable
    /// the note's `<Logic>` blocks define in scope, running the blocks in order. A block that
    /// fails still leaves the variables it set before failing.
    pub fn eval_expression(&self, expression: &str) -> Result<Dynamic, String> {
        let library = self.library();
        let engine = build_engine(None);
        let mut scope = self.variables(&engine, &library);
        let ast = engine.compile_with_scope(&scope, expression)
                        .map_err(|e| format!("Couldn't read `{}`: {}", expression, e))?;
        engine.eval_ast_with_scope::<Dynamic>(&mut scope, &library.merge(&ast))
              .map_err(|e| format!("`{}` failed: {}", expression, e))
    }

    /// The variables left by running every block in order. Cached per document version; blocks
    /// are only ever added, so a newer version runs just the blocks added since.
    fn variables(&self, engine: &Engine, library: &AST) -> Scope<'static> {
        let (version, sources, ran, scope) = {
            let inner = self.0.lock();
            match &inner.variables {
                Some((v, _, scope)) if *v == inner.version => return scope.clone(),
                Some((_, ran, scope)) if *ran <= inner.sources.len() => {
                    (inner.version, inner.sources.clone(), *ran, scope.clone())
                }
                _ => (inner.version, inner.sources.clone(), 0, Scope::new()),
            }
        };
        // A new block that defines functions can change what earlier blocks do (functions are
        // hoisted), so then every block runs again.
        let (ran, mut scope) = if sources[ran..].iter()
                                                .any(|s| engine.compile(s).map(|a| a.iter_functions().next().is_some()).unwrap_or(false))
        {
            (0, Scope::new())
        } else {
            (ran, scope)
        };
        for source in &sources[ran..] {
            if let Ok(ast) = engine.compile_with_scope(&scope, source) {
                let _ = engine.eval_ast_with_scope::<Dynamic>(&mut scope, &library.merge(&ast));
            }
        }
        self.0.lock().variables = Some((version, sources.len(), scope.clone()));
        scope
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

/// Conundrum source a block returns with `cdrm(…)`, which the `Logic` component renders as part
/// of the note instead of showing it as a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConundrumSource(pub String);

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

    /// Calls a function with any arguments (arrays included) and returns what it returned.
    pub fn call(&self, name: &str, args: Vec<Dynamic>) -> Result<Dynamic, String> {
        let mut scope = Scope::new();
        self.engine.call_fn::<Dynamic>(&mut scope, &self.ast, name, args).map_err(|e| format!("{}", e))
    }

    /// Calls a function numpy style: once with every input as an array, expecting an array of
    /// the same length back. Functions that only work on single
    /// numbers (an `if x > 0`, say) are called once per point instead. Points that fail are NaN;
    /// if every point fails, the first error is returned.
    pub fn call_vectorized(&self, name: &str, inputs: &[&[f64]]) -> Result<Vec<f64>, String> {
        let n = inputs.first().map(|i| i.len()).unwrap_or(0);
        let as_array = |values: &[f64]| -> Dynamic {
            Dynamic::from_array(values.iter().map(|v| Dynamic::from_float(*v as FLOAT)).collect())
        };
        let whole = self.call(name, inputs.iter().map(|i| as_array(i)).collect());
        // Only an array back means the function worked on arrays. A single number could be a
        // constant, or a per-number function that compared an array with a number (Rhai says
        // `false` instead of failing), so those run once per point.
        if let Ok(array) = whole.clone().and_then(|v| v.into_array().map_err(|t| t.to_string())) {
            if array.len() == n {
                return Ok(array.iter().map(dynamic_to_f64).collect());
            }
        }
        let mut first_error: Option<String> = None;
        let values: Vec<f64> = (0..n).map(|k| {
                                         let args = inputs.iter().map(|i| Dynamic::from_float(i[k] as FLOAT)).collect();
                                         match self.call(name, args) {
                                             Ok(v) => dynamic_to_f64(&v),
                                             Err(e) => {
                                                 first_error.get_or_insert(e);
                                                 f64::NAN
                                             }
                                         }
                                     })
                                     .collect();
        if n > 0 && values.iter().all(|v| v.is_nan()) {
            return Err(first_error.or_else(|| whole.err())
                                  .unwrap_or_else(|| String::from("the function didn't return numbers")));
        }
        Ok(values)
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
    // Symbolic math: `expr`, `sym`, `diff`, `integrate`, `taylor`, `solve`, `latex`, `lambdify`, ….
    cdrm_math::register(&mut engine);
    // Physical constants: `Const::c`, `Const::mu_0`, `Const::M_earth`, ….
    super::physical_constants::register(&mut engine);
    engine
}

/// Elementwise math on arrays, numpy style: `sin(x)`, `x * 2.0`, `x + y` and `x ** 2` work on
/// arrays of numbers as well as on single numbers. This replaces Rhai's array `+`
/// (concatenation) with elementwise addition; use `append` to join arrays.
fn register_array_math(engine: &mut Engine) {
    fn map(a: &Array, f: impl Fn(f64) -> f64) -> Array {
        a.iter().map(|v| Dynamic::from_float(f(dynamic_to_f64(v)) as FLOAT)).collect()
    }
    fn zip(a: &Array, b: &Array, f: impl Fn(f64, f64) -> f64) -> Array {
        a.iter()
         .zip(b.iter())
         .map(|(x, y)| Dynamic::from_float(f(dynamic_to_f64(x), dynamic_to_f64(y)) as FLOAT))
         .collect()
    }
    macro_rules! binary {
        ($op:literal, $f:expr) => {
            engine.register_fn($op, |a: Array, b: Array| zip(&a, &b, $f));
            engine.register_fn($op, |a: Array, b: FLOAT| map(&a, |x| ($f)(x, b as f64)));
            engine.register_fn($op, |a: FLOAT, b: Array| map(&b, |y| ($f)(a as f64, y)));
            engine.register_fn($op, |a: Array, b: INT| map(&a, |x| ($f)(x, b as f64)));
            engine.register_fn($op, |a: INT, b: Array| map(&b, |y| ($f)(a as f64, y)));
        };
    }
    binary!("+", |x: f64, y: f64| x + y);
    binary!("-", |x: f64, y: f64| x - y);
    binary!("*", |x: f64, y: f64| x * y);
    binary!("/", |x: f64, y: f64| x / y);
    binary!("%", |x: f64, y: f64| x % y);
    binary!("**", |x: f64, y: f64| x.powf(y));
    binary!("atan2", |y: f64, x: f64| y.atan2(x));
    engine.register_fn("-", |a: Array| map(&a, |x| -x));

    macro_rules! unary {
        ($($name:literal => $f:expr),* $(,)?) => {
            $(engine.register_fn($name, |a: Array| map(&a, $f));)*
        };
    }
    unary!("sin" => f64::sin, "cos" => f64::cos, "tan" => f64::tan,
           "asin" => f64::asin, "acos" => f64::acos, "atan" => f64::atan,
           "sinh" => f64::sinh, "cosh" => f64::cosh, "tanh" => f64::tanh,
           "exp" => f64::exp, "ln" => f64::ln, "log" => f64::log10, "sqrt" => f64::sqrt,
           "abs" => f64::abs, "floor" => f64::floor, "ceiling" => f64::ceil, "round" => f64::round,
           "sign" => f64::signum);
}

/// The first pieces of a numpy-like API, with elementwise array math.
fn register_helpers(engine: &mut Engine) {
    register_array_math(engine);
    // `cdrm(text)`: Conundrum for the note to render, built with Rhai's own `${…}` interpolation:
    // cdrm(`$$ \gamma = ${gamma.latex()} $$`).
    engine.register_type_with_name::<ConundrumSource>("Conundrum")
          .register_fn("cdrm", |source: &str| ConundrumSource(source.to_string()))
          .register_fn("to_string", |s: &mut ConundrumSource| s.0.clone())
          .register_fn("to_debug", |s: &mut ConundrumSource| format!("cdrm({:?})", s.0));
    engine.register_fn("arange", |start: FLOAT, end: FLOAT, step: FLOAT| -> Array {
        if step == 0.0 || (end - start) / step < 0.0 {
            return Array::new();
        }
        let n = ((end - start) / step).ceil().min(100_000.0) as usize;
        (0..n).map(|i| Dynamic::from_float(start + step * i as FLOAT)).collect()
    });
    engine.register_fn("zeros", |n: INT| -> Array { vec![Dynamic::from_float(0.0); n.clamp(0, 100_000) as usize] });
    engine.register_fn("ones", |n: INT| -> Array { vec![Dynamic::from_float(1.0); n.clamp(0, 100_000) as usize] });
    engine.register_fn("min", |values: Array| -> FLOAT {
        values.iter().map(|v| dynamic_to_f64(v) as FLOAT).fold(FLOAT::NAN, FLOAT::min)
    });
    engine.register_fn("max", |values: Array| -> FLOAT {
        values.iter().map(|v| dynamic_to_f64(v) as FLOAT).fold(FLOAT::NAN, FLOAT::max)
    });
    engine.register_fn("cumsum", |values: Array| -> Array {
        let mut total = 0.0;
        values.iter()
              .map(|v| {
                  total += dynamic_to_f64(v);
                  Dynamic::from_float(total as FLOAT)
              })
              .collect()
    });
    engine.register_fn("std", |values: Array| -> FLOAT {
        let n = values.len() as f64;
        if n == 0.0 {
            return FLOAT::NAN;
        }
        let mean = values.iter().map(dynamic_to_f64).sum::<f64>() / n;
        (values.iter().map(|v| (dynamic_to_f64(v) - mean).powi(2)).sum::<f64>() / n).sqrt() as FLOAT
    });
    fn linspace(start: FLOAT, end: FLOAT, count: INT) -> Array {
        let n = count.max(0) as usize;
        match n {
            0 => Array::new(),
            1 => vec![Dynamic::from_float(start)],
            _ => {
                let step = (end - start) / ((n - 1) as FLOAT);
                (0..n).map(|i| Dynamic::from_float(start + step * i as FLOAT)).collect()
            }
        }
    }
    // Whole-number bounds work too: `linspace(0, 10, 50)`.
    engine.register_fn("linspace", linspace);
    engine.register_fn("linspace", |start: INT, end: INT, count: INT| linspace(start as FLOAT, end as FLOAT, count));
    engine.register_fn("linspace", |start: INT, end: FLOAT, count: INT| linspace(start as FLOAT, end, count));
    engine.register_fn("linspace", |start: FLOAT, end: INT, count: INT| linspace(start, end as FLOAT, count));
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

    fn floats(value: Dynamic) -> Vec<f64> {
        value.into_array().expect("an array").iter().map(dynamic_to_f64).collect()
    }

    #[test]
    fn expressions_run_blocks_in_order() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = 1;");
        runtime.register_source("let a = a + 10;");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 11);
    }

    #[test]
    fn a_failing_block_keeps_what_it_set_and_later_blocks_still_run() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = 1;\nlet b = undefined_fn();\nlet c = 3;");
        runtime.register_source("let d = a + 1;");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 1);
        assert_eq!(runtime.eval_expression("d").unwrap().as_int().unwrap(), 2);
        assert!(runtime.eval_expression("c").is_err(), "Nothing after the failure runs");
    }

    #[test]
    fn a_block_that_does_not_compile_is_skipped() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = 1;");
        runtime.register_source("let = = ;");
        runtime.register_source("let b = a * 5;");
        assert_eq!(runtime.eval_expression("b").unwrap().as_int().unwrap(), 5);
    }

    #[test]
    fn new_blocks_invalidate_the_cached_variables() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = 1;");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 1);
        runtime.register_source("let a = 2;");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 2);
        runtime.register_source("let b = 3;");
        assert_eq!(runtime.eval_expression("a + b").unwrap().as_int().unwrap(), 5);
    }

    #[test]
    fn new_blocks_run_on_top_of_the_cached_variables() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = 1;");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 1);
        runtime.register_source("let b = a + 1;");
        assert_eq!(runtime.eval_expression("b").unwrap().as_int().unwrap(), 2);
        runtime.register_source("let a = 10;");
        assert_eq!(runtime.eval_expression("a + b").unwrap().as_int().unwrap(), 12);
    }

    #[test]
    fn a_new_function_reruns_the_blocks_that_needed_it() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = triple(2);");
        assert!(runtime.eval_expression("a").is_err(), "`triple` isn't defined yet");
        runtime.register_source("fn triple(v) { v * 3 }");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 6);
    }

    #[test]
    fn an_expression_cannot_change_the_note_variables() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let x = [1.0, 2.0, 3.0];");
        assert_eq!(runtime.eval_expression("{ x.push(4.0); x.len() }").unwrap().as_int().unwrap(), 4);
        assert_eq!(runtime.eval_expression("{ x = 0; x }").unwrap().as_int().unwrap(), 0);
        assert_eq!(runtime.eval_expression("x.len()").unwrap().as_int().unwrap(), 3);
    }

    #[test]
    fn expressions_call_functions_from_any_block() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let x = [1.0, 2.0];");
        // Defined after the variable, in a later block: functions are hoisted.
        runtime.register_source("fn square(v) { v * v }");
        assert_eq!(floats(runtime.eval_expression("x.map(|v| square(v))").unwrap()), vec![1.0, 4.0]);
        assert_eq!(runtime.eval_expression("square(3)").unwrap().as_int().unwrap(), 9);
    }

    #[test]
    fn expressions_get_the_helpers_and_constants() {
        let runtime = LogicRuntime::default();
        assert_eq!(floats(runtime.eval_expression("linspace(0.0, 1.0, 3)").unwrap()), vec![0.0, 0.5, 1.0]);
        for mixed in ["linspace(0, 10, 3)", "linspace(0, 10.0, 3)", "linspace(0.0, 10, 3)"] {
            assert_eq!(floats(runtime.eval_expression(mixed).unwrap()), vec![0.0, 5.0, 10.0], "{}", mixed);
        }
        assert_eq!(dynamic_to_f64(&runtime.eval_expression("Const::c").unwrap()), 299_792_458.0);
        assert_eq!(floats(runtime.eval_expression("[1.0, 2.0] * 2.0").unwrap()), vec![2.0, 4.0]);
    }

    #[test]
    fn printing_blocks_and_expressions_are_fine() {
        let runtime = LogicRuntime::default();
        runtime.register_source("print(\"hi\");\nlet a = 1;");
        assert_eq!(runtime.eval_expression("{ print(a); a }").unwrap().as_int().unwrap(), 1);
    }

    #[test]
    fn a_runaway_expression_or_block_stops() {
        let runtime = LogicRuntime::default();
        runtime.register_source("let a = 1;\nloop {}");
        assert_eq!(runtime.eval_expression("a").unwrap().as_int().unwrap(), 1);
        assert!(runtime.eval_expression("loop {}").is_err());
    }

    #[test]
    fn bad_expressions_report_what_went_wrong() {
        let runtime = LogicRuntime::default();
        let unreadable = runtime.eval_expression("1 +").unwrap_err();
        assert!(unreadable.contains("1 +"), "{}", unreadable);
        let failed = runtime.eval_expression("missing_variable").unwrap_err();
        assert!(failed.contains("missing_variable"), "{}", failed);
    }

    #[test]
    fn expressions_see_the_variables_from_the_reported_note() {
        let runtime = LogicRuntime::default();
        runtime.register_source(
            "let v = sym(\"v\");\nlet c = sym(\"c\");\nlet gamma = 1 / sqrt(1 - v**2 / c**2);\nlet f_gamma = lambdify(gamma.subs(#{ \"c\": Const::c }));\nlet x = linspace(0.0, Const::c, 50);\ngamma",
        );
        let x = floats(runtime.eval_expression("x").unwrap_or_else(|e| panic!("x: {}", e)));
        assert_eq!(x.len(), 50);
        assert_eq!(x[0], 0.0);
        assert!((x[49] - 299_792_458.0).abs() < 1e-6, "{}", x[49]);
    }

    #[test]
    fn expressions_see_logic_variables() {
        let runtime = LogicRuntime::default();
        runtime.register_source("fn double(v) { v * 2.0 }\nlet x = [1.0, 2.0, 3.0];");
        runtime.register_source("let n = x.len();");
        let value = runtime.eval_expression("x").unwrap().into_array().unwrap();
        assert_eq!(value.len(), 3);
        assert_eq!(runtime.eval_expression("n").unwrap().as_int().unwrap(), 3);
        let doubled = runtime.eval_expression("x.map(|v| double(v))").unwrap().into_array().unwrap();
        assert_eq!(dynamic_to_f64(&doubled[2]), 6.0);
        assert!(runtime.eval_expression("missing").is_err());
    }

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

    #[test]
    fn array_math_is_elementwise() {
        let runtime = LogicRuntime::default();
        let source = "let x = [1.0, 2.0, 3.0]; x * 2.0 + x ** 2";
        runtime.register_source(source);
        assert_eq!(runtime.evaluate(source).value.as_deref(), Some("[3, 8, 15]"));
    }

    #[test]
    fn calls_functions_numpy_style_with_a_per_point_fallback() {
        let runtime = LogicRuntime::default();
        let compiled = runtime.compile_with_library("fn __a(x) { sin(x) * 0.0 + x }\nfn __b(x) { if x > 1.0 { x } else { 0.0 } }\nfn __c(x, y) { x * y }\nfn __d(x) { 2 }")
                              .expect("Compiles");
        let xs = [0.0, 1.0, 2.0];
        assert_eq!(compiled.call_vectorized("__a", &[&xs]).unwrap(), vec![0.0, 1.0, 2.0]);
        assert_eq!(compiled.call_vectorized("__b", &[&xs]).unwrap(), vec![0.0, 0.0, 2.0]);
        assert_eq!(compiled.call_vectorized("__c", &[&xs, &xs]).unwrap(), vec![0.0, 1.0, 4.0]);
        assert_eq!(compiled.call_vectorized("__d", &[&xs]).unwrap(), vec![2.0, 2.0, 2.0]);
    }

    #[test]
    fn fingerprint_follows_the_code() {
        let runtime = LogicRuntime::default();
        let before = runtime.fingerprint();
        runtime.register_source("fn f(x) { x }");
        assert_ne!(before, runtime.fingerprint());
    }
}
