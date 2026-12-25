//! The Rhai runtime shared by every `<Logic>` block, property and plot in one document.
//!
//! A note's `<Logic>` blocks are the cells of a notebook: they run in the order they're written,
//! each starting with the variables the ones above it left. Functions are shared in both
//! directions, so a function defined in any block works everywhere in the note (hoisted).
//!
//! 1. **Parsing** registers each block as a cell. A property (`x={speeds}`) is evaluated as it's
//!    parsed, with the variables of the cells above it, so those cells run then.
//! 2. **[`LogicRuntime::seal`]** ends parsing: the list of cells is fixed, and the rest run, in
//!    order, on that thread.
//! 3. **Rendering** happens on many threads at once, and only reads the results.
//!
//! No lock is held while Rhai runs. Results are kept between compiles in a
//! [`StateCache`](super::logic_state::StateCache).

use std::{
    collections::{HashMap, hash_map::DefaultHasher},
    fmt,
    hash::{Hash, Hasher},
    sync::{Arc, LazyLock},
};

use parking_lot::Mutex;
use rhai::{
    AST, Array, Dynamic, Engine, EvalAltResult, FLOAT, INT, Module, ModuleResolver, Position, Scope, Shared,
};

use crate::{
    lang::runtime::state::ui_params::UIParams,
    ecosystem::modules::{
        builtin::linear_algebra::Matrix,
        import_scanner::ImportStatement,
        module_session::{LibraryAccess, ModuleSession, Reads, SessionResolver},
    },
    parsers::conundrum::rhai::{
        logic_cell::{CellHandle, CellRef, LogicCell},
        logic_state::{CellResult, SavedState, StateCache, StateKey, next_key, tidy},
        rhai_value_format::format_dynamic,
    },
};

#[cfg(not(target_arch = "wasm32"))]
use crate::ecosystem::modules::builtin::table::{self, Table};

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
    /// CSV of the first rows when the final value is a table, shown as a `<Table>`. `value` holds
    /// the same as text, with how many rows are left.
    pub value_table: Option<String>,
    /// The language of the final value when it's generated code (`cdrm_math::Code`), shown as a
    /// code block. `value` holds the code.
    pub value_code: Option<String>,
    /// A compile or runtime error, formatted with its position.
    pub error: Option<String>,
}

impl LogicOutcome {
    fn error(message: String) -> Self {
        LogicOutcome { error: Some(message),
                       ..Default::default() }
    }
}

struct LogicRuntimeInner {
    /// The note's cells in order, apart from private and late ones.
    cells: Vec<CellRef>,
    /// Parsing is done: the list of cells doesn't change any more.
    sealed: bool,
    /// The notebook, once sealed.
    notebook: Option<Arc<Notebook>>,
    /// The functions of the cells so far, by the key of the code they came from.
    library: Option<(StateKey, Arc<AST>)>,
    /// What this note's cells showed. Kept here too, so rendering never depends on the cache.
    outcomes: HashMap<StateKey, LogicOutcome>,
    /// The last state saved, which may be too large for the cache.
    latest: Option<(StateKey, Arc<SavedState>)>,
    /// The engine for properties, for the cells up to this key. Key 0 is a note with no imports.
    property_engine: Option<(StateKey, Arc<Engine>)>,
    modules: Arc<ModuleSession>,
    cache: Arc<StateCache>,
}

/// The note's cells at one moment, with the functions they share.
struct Notebook {
    cells: Vec<Arc<LogicCell>>,
    /// Each cell's key: its code, everything above it, and the note's functions.
    keys: Vec<StateKey>,
    library: Arc<AST>,
}

/// The modules some code can use, and what loading them read.
#[derive(Default)]
struct Imports {
    aliases: Vec<(String, Shared<Module>)>,
    reads: Reads,
}

impl Imports {
    /// Loads what `statements` import. `carried` ones also count for the code that follows.
    fn load(&mut self, modules: &ModuleSession, statements: &[ImportStatement], carried: bool) {
        for statement in statements {
            let Some(path) = &statement.path else { continue };
            let import = modules.import(path);
            self.reads.add(&import.reads);
            if let (true, true, Some(alias)) = (carried, statement.top_level, &statement.alias) {
                // One that failed still takes the name, so code below can't get an older module
                // that had it.
                let module = import.module.unwrap_or_else(|_| {
                                              let mut empty = Module::new();
                                              empty.set_id(path.clone());
                                              empty.build_index();
                                              empty.into()
                                          });
                self.aliases.retain(|(name, _)| name != alias);
                self.aliases.push((alias.clone(), module));
            }
        }
    }

    /// Lets code on `engine` use these modules.
    fn register(&self, engine: &mut Engine) {
        for (alias, module) in &self.aliases {
            engine.register_static_module(alias, module.clone());
        }
    }
}

/// Cheap to clone: clones share the same runtime, so nested parse states see one notebook.
#[derive(Clone)]
pub struct LogicRuntime(Arc<Mutex<LogicRuntimeInner>>);

impl Default for LogicRuntime {
    fn default() -> Self {
        LogicRuntime::with_cache(StateCache::shared())
    }
}

impl fmt::Debug for LogicRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.0.lock();
        f.debug_struct("LogicRuntime").field("cells", &inner.cells.len()).field("sealed", &inner.sealed).finish()
    }
}

impl LogicRuntime {
    pub fn with_cache(cache: Arc<StateCache>) -> LogicRuntime {
        LogicRuntime(Arc::new(Mutex::new(LogicRuntimeInner { cells: Vec::new(),
                                                             sealed: false,
                                                             notebook: None,
                                                             library: None,
                                                             outcomes: HashMap::new(),
                                                             latest: None,
                                                             property_engine: None,
                                                             modules: Arc::default(),
                                                             cache })))
    }

    /// Lets blocks read datasets from the host's asset library.
    pub fn use_library(&self, library: &UIParams) {
        self.modules().use_library(library.clone());
    }

    /// The datasets the note's blocks and properties have read so far.
    pub fn dataset_names(&self) -> Vec<String> {
        self.modules().dataset_names()
    }

    /// Runs SQL for a component, on `table` (as `self`), and on the same versions of the datasets
    /// that the note's blocks see. With `data`, `self` is that dataset.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn sql(&self, query: &str, table: Option<&Table>, data: Option<&str>) -> Result<Table, String> {
        let modules = self.modules();
        let read = |name: &str| {
            let dataset = modules.dataset(name).ok_or_else(|| modules.missing_dataset(name))?;
            Table::from_dataset(&dataset.dataset).map_err(|e| table::message(*e))
        };
        off_the_render_threads(|| {
            let from_data = match (table, data) {
                (None, Some(name)) => Some(read(name)?),
                _ => None,
            };
            table::sql_on(query, table.or(from_data.as_ref()), read)
        })
    }

    /// Adds a block to the note, after the ones already there. It counts for as long as the handle
    /// is kept, until [`LogicRuntime::seal`].
    pub fn register_cell(&self, source: &str, private: bool) -> CellHandle {
        let mut inner = self.0.lock();
        let handle = CellHandle::new(source, private, inner.sealed);
        if !private && !inner.sealed {
            inner.cells.push(CellRef::Weak(Arc::downgrade(&handle.0)));
        }
        handle
    }

    /// Adds code that counts whether or not its handle is kept.
    pub fn register_source(&self, source: &str) -> CellHandle {
        let mut inner = self.0.lock();
        let handle = CellHandle::new(source, false, inner.sealed);
        if !inner.sealed {
            inner.cells.push(CellRef::Strong(Arc::clone(&handle.0)));
        }
        handle
    }

    /// Adds another runtime's cells after this one's (for state parsed separately and merged in).
    pub fn absorb(&self, other: &LogicRuntime) {
        if Arc::ptr_eq(&self.0, &other.0) {
            return;
        }
        let cells = other.0.lock().cells.clone();
        let mut inner = self.0.lock();
        if !inner.sealed {
            inner.cells.extend(cells);
        }
    }

    /// Ends parsing: fixes the note's cells, keeping them even if their components are dropped,
    /// and runs the ones no property needed yet.
    pub fn seal(&self) {
        {
            let mut inner = self.0.lock();
            if inner.sealed {
                return;
            }
            let cells = inner.cells.iter().filter_map(CellRef::get).map(CellRef::Strong).collect();
            inner.cells = cells;
            inner.sealed = true;
        }
        let notebook = self.notebook();
        self.variables_after(&notebook, notebook.cells.len());
        for index in 0..notebook.cells.len() {
            self.outcome_of(&notebook, index);
        }
    }

    /// What a block showed.
    pub fn evaluate(&self, cell: &CellHandle) -> LogicOutcome {
        let cell = &cell.0;
        let notebook = self.notebook();
        if !cell.private {
            if let Some(index) = notebook.cells.iter().position(|c| Arc::ptr_eq(c, cell)) {
                return self.outcome_of(&notebook, index);
            }
            if cell.late {
                let last = notebook.keys.last().copied().unwrap_or_default();
                let imports = self.imports(&notebook, notebook.cells.len(), Some(cell));
                return self.outcome_with(next_key(last, "late", &cell.source), cell, &notebook.library, imports, || {
                               self.variables_after(&notebook, notebook.cells.len())
                           });
            }
        }
        let mut imports = Imports::default();
        imports.load(&self.modules(), &cell.imports, true);
        self.outcome_with(next_key(0, "alone", &cell.source), cell, &AST::empty(), imports, || (Scope::new(), Reads::default()))
    }

    fn modules(&self) -> Arc<ModuleSession> {
        Arc::clone(&self.0.lock().modules)
    }

    /// What the first `count` cells, then `last`, can use between them. Functions work everywhere
    /// in the note, so what they import inside themselves is loaded wherever they're defined.
    fn imports(&self, notebook: &Notebook, count: usize, last: Option<&LogicCell>) -> Imports {
        let modules = self.modules();
        let mut imports = Imports::default();
        for (index, cell) in notebook.cells.iter().enumerate() {
            if index < count || (!cell.imports.is_empty() && cell.defines_functions()) {
                imports.load(&modules, &cell.imports, index < count);
            }
        }
        if let Some(cell) = last {
            imports.load(&modules, &cell.imports, true);
        }
        imports
    }

    /// A hash of every block's code, for caching results that depend on the note's functions
    /// (plot data, say): it changes whenever any `Logic` block, or a module one imports, changes.
    pub fn fingerprint(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        let notebook = self.notebook();
        for cell in &notebook.cells {
            cell.source.hash(&mut hasher);
        }
        for read in self.imports(&notebook, notebook.cells.len(), None).reads.iter() {
            read.hash(&mut hasher);
        }
        hasher.finish()
    }

    /// Compiles `functions` (Rhai `fn` definitions, e.g. generated from arrow functions) together
    /// with the document's library, for calling with `call`.
    pub fn compile_with_library(&self, functions: &str) -> Result<CompiledFunctions, String> {
        let notebook = self.notebook();
        let library = Arc::clone(&notebook.library);
        let mut engine = build_engine(None);
        engine.set_module_resolver(SessionResolver(self.modules()));
        self.imports(&notebook, notebook.cells.len(), None).register(&mut engine);
        let ast = engine.compile(functions).map_err(|e| format!("Couldn't read this function: {}", e))?;
        Ok(CompiledFunctions { engine,
                               ast: library.merge(&ast) })
    }

    /// Evaluates a Rhai expression (a component property such as `x={x}`) with the variables of
    /// the cells registered so far: during parsing, the blocks above it. A block that fails still
    /// leaves the variables it set before failing. The expression can't change them.
    pub fn eval_expression(&self, expression: &str) -> Result<Dynamic, String> {
        let notebook = self.notebook();
        let (mut scope, _) = self.variables_after(&notebook, notebook.cells.len());
        let engine = self.property_engine(&notebook);
        let ast = engine.compile_with_scope(&scope, expression)
                        .map_err(|e| format!("Couldn't read `{}`: {}", expression, e))?;
        let ast = notebook.library.merge(&ast);
        off_the_render_threads(|| engine.eval_ast_with_scope::<Dynamic>(&mut scope, &ast))
              .map_err(|e| format!("`{}` failed: {}", expression, e))
    }

    /// An engine that can read the library's arrays, with the modules the cells so far import.
    fn property_engine(&self, notebook: &Notebook) -> Arc<Engine> {
        // Without imports, one engine does for the whole note.
        let imports = notebook.cells.iter().any(|cell| !cell.imports.is_empty());
        let key = if imports { notebook.keys.last().copied().unwrap_or_default() } else { StateKey::default() };
        if let Some((known, engine)) = &self.0.lock().property_engine {
            if *known == key {
                return Arc::clone(engine);
            }
        }
        let mut engine = build_engine(None);
        engine.set_module_resolver(SessionResolver(self.modules()));
        self.imports(notebook, notebook.cells.len(), None).register(&mut engine);
        // Nothing a property gives is kept for the next compile, so what it reads isn't recorded.
        LibraryAccess::give(&mut engine, self.modules());
        let engine = Arc::new(engine);
        self.0.lock().property_engine = Some((key, Arc::clone(&engine)));
        engine
    }

    fn cache(&self) -> Arc<StateCache> {
        Arc::clone(&self.0.lock().cache)
    }

    fn notebook(&self) -> Arc<Notebook> {
        let (cells, sealed, known_library) = {
            let mut inner = self.0.lock();
            if let Some(notebook) = &inner.notebook {
                return Arc::clone(notebook);
            }
            inner.cells.retain(|cell| cell.get().is_some());
            let cells: Vec<Arc<LogicCell>> = inner.cells.iter().filter_map(CellRef::get).collect();
            (cells, inner.sealed, inner.library.clone())
        };

        // Cells that don't compile contribute nothing; they show their own error.
        let functions: Vec<&Arc<LogicCell>> = cells.iter().filter(|cell| cell.defines_functions()).collect();
        let functions_key = functions.iter().fold(0, |key, cell| next_key(key, "functions", &cell.source));
        let library = match known_library {
            Some((key, library)) if key == functions_key => library,
            _ => {
                let mut library = AST::empty();
                for ast in functions.iter().filter_map(|cell| cell.compiled().ok()) {
                    library = library.merge(&ast.clone_functions_only());
                }
                Arc::new(library)
            }
        };
        let keys = cells.iter()
                        .scan(functions_key, |key, cell| {
                            *key = next_key(*key, "cell", &cell.source);
                            Some(*key)
                        })
                        .collect();
        let notebook = Arc::new(Notebook { cells,
                                           keys,
                                           library: Arc::clone(&library) });
        let mut inner = self.0.lock();
        inner.library = Some((functions_key, library));
        if sealed {
            inner.notebook = Some(Arc::clone(&notebook));
        }
        notebook
    }

    fn saved_state(&self, key: StateKey) -> Option<Arc<SavedState>> {
        let (cache, modules) = {
            let inner = self.0.lock();
            if let Some((latest, state)) = &inner.latest {
                if *latest == key {
                    return Some(Arc::clone(state));
                }
            }
            (Arc::clone(&inner.cache), Arc::clone(&inner.modules))
        };
        cache.get(key).filter(|result| modules.unchanged(&result.reads))?.state
    }

    /// The variables after the first `count` cells, as a copy the caller can change. Starts from
    /// the nearest saved state and runs the rest. Also gives everything those cells read.
    fn variables_after(&self, notebook: &Notebook, count: usize) -> (Scope<'static>, Reads) {
        let saved = (0..count).rev()
                              .find_map(|i| self.saved_state(notebook.keys[i]).map(|state| (i + 1, state.scope.clone(), (*state.reads).clone())));
        let (start, mut scope, mut reads) = saved.unwrap_or_else(|| (0, Scope::new(), Reads::default()));
        if start == count {
            return (scope, reads);
        }
        let mut runner = CellRunner::new(self.cache(), self.modules());
        for index in start..count {
            let imports = self.imports(notebook, index + 1, None);
            imports.register(&mut runner.engine);
            let outcome = runner.run(&notebook.cells[index], &notebook.library, &mut scope);
            reads.add(&imports.reads);
            reads.add(&runner.datasets.take_reads());
            scope = self.store(notebook.keys[index], outcome, scope, reads.clone());
        }
        (scope, reads)
    }

    fn outcome_of(&self, notebook: &Notebook, index: usize) -> LogicOutcome {
        let imports = self.imports(notebook, index + 1, None);
        self.outcome_with(notebook.keys[index], &notebook.cells[index], &notebook.library, imports, || {
                self.variables_after(notebook, index)
            })
    }

    /// The outcome with this key, running the cell on `variables()` if it isn't known.
    fn outcome_with(&self,
                    key: StateKey,
                    cell: &LogicCell,
                    library: &AST,
                    imports: Imports,
                    variables: impl FnOnce() -> (Scope<'static>, Reads))
                    -> LogicOutcome {
        let (cache, modules) = {
            let inner = self.0.lock();
            if let Some(outcome) = inner.outcomes.get(&key) {
                return outcome.clone();
            }
            (Arc::clone(&inner.cache), Arc::clone(&inner.modules))
        };
        if let Some(result) = cache.get(key).filter(|result| modules.unchanged(&result.reads)) {
            self.0.lock().outcomes.insert(key, result.outcome.clone());
            return result.outcome;
        }
        let (mut scope, mut reads) = variables();
        let mut runner = CellRunner::new(cache, modules);
        imports.register(&mut runner.engine);
        let outcome = runner.run(cell, library, &mut scope);
        reads.add(&imports.reads);
        reads.add(&runner.datasets.take_reads());
        self.store(key, outcome.clone(), scope, reads);
        outcome
    }

    /// Keeps a cell's outcome, and the variables after it if they can be copied. Returns the
    /// variables to go on with.
    fn store(&self, key: StateKey, outcome: LogicOutcome, scope: Scope<'static>, reads: Reads) -> Scope<'static> {
        let reads = Arc::new(reads);
        let (scope, state) = match tidy(scope) {
            Ok(scope) => {
                let state = Arc::new(SavedState::new(scope.clone(), Arc::clone(&reads)));
                (scope, Some(state))
            }
            Err(scope) => (scope, None),
        };
        let cache = {
            let mut inner = self.0.lock();
            inner.outcomes.insert(key, outcome.clone());
            if let Some(state) = &state {
                inner.latest = Some((key, Arc::clone(state)));
            }
            Arc::clone(&inner.cache)
        };
        cache.insert(key, CellResult { outcome,
                                       state,
                                       reads });
        scope
    }
}

/// Runs cells one after another on one engine.
struct CellRunner {
    engine: Engine,
    printed: Arc<Mutex<Vec<String>>>,
    cache: Arc<StateCache>,
    datasets: LibraryAccess,
}

impl CellRunner {
    fn new(cache: Arc<StateCache>, modules: Arc<ModuleSession>) -> CellRunner {
        let printed = Arc::new(Mutex::new(Vec::new()));
        let mut engine = build_engine(Some(Arc::clone(&printed)));
        engine.set_module_resolver(SessionResolver(Arc::clone(&modules)));
        let datasets = LibraryAccess::give(&mut engine, modules);
        CellRunner { engine,
                     datasets,
                     printed,
                     cache }
    }

    fn run(&self, cell: &LogicCell, library: &AST, scope: &mut Scope<'static>) -> LogicOutcome {
        self.cache.count_run();
        let ast = match cell.compiled() {
            Ok(ast) => ast,
            Err(problem) => return LogicOutcome::error(problem.to_string()),
        };
        self.printed.lock().clear();
        // The library supplies every note-level function; the block's own definitions (merged
        // last) win over anything with the same signature.
        let ast = library.merge(ast);
        let result = off_the_render_threads(|| self.engine.eval_ast_with_scope::<Dynamic>(scope, &ast));
        let printed = std::mem::take(&mut *self.printed.lock());
        match result {
            Ok(value) => {
                let conundrum = value.clone().try_cast::<ConundrumSource>().map(|s| s.0);
                LogicOutcome { printed,
                               value: conundrum.clone().or_else(|| format_dynamic(&value)),
                               value_latex: value_latex(&value),
                               value_conundrum: conundrum,
                               value_table: value_table(&value),
                               value_code: value.read_lock::<cdrm_math::Code>().map(|code| code.language.fence().to_string()),
                               error: None }
            }
            Err(e) => LogicOutcome { printed,
                                     error: Some(format!("{}", e)),
                                     ..Default::default() },
        }
    }
}

/// A value that's shown as math.
fn value_latex(value: &Dynamic) -> Option<String> {
    if let Some(expression) = value.read_lock::<cdrm_math::Expr>() {
        return Some(expression.latex());
    }
    value.read_lock::<Matrix>().map(|matrix| matrix.latex())
}

#[cfg(not(target_arch = "wasm32"))]
fn value_table(value: &Dynamic) -> Option<String> {
    value.read_lock::<Table>().map(|table| table.to_csv(table::SHOWN_ROWS))
}

#[cfg(target_arch = "wasm32")]
fn value_table(_: &Dynamic) -> Option<String> {
    None
}

/// Runs a note's code on a plain thread when this is a rayon one. Tables work on Polars' own
/// threads, and a rayon thread that waits for those runs other queued renders in the meantime,
/// nested on this one's stack.
fn off_the_render_threads<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    #[cfg(not(target_arch = "wasm32"))]
    if rayon::current_thread_index().is_some() {
        return std::thread::scope(|threads| {
            threads.spawn(work).join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
    }
    work()
}

/// The engine for compiling.
static SILENT_ENGINE: LazyLock<Engine> = LazyLock::new(|| build_engine(None));

/// Compiles a block's code.
pub(super) fn compile(source: &str) -> Result<AST, String> {
    SILENT_ENGINE.compile(source).map_err(|e| format!("Couldn't read this Rhai code: {}", e))
}

/// Refuses every `import`, on engines that aren't running a note's code. Without it, Rhai's default engine loads `.rhai` files from any path on
/// the computer, so a shared note could run them, and one that uses them breaks everywhere else.
struct NoImports;

impl ModuleResolver for NoImports {
    fn resolve(&self,
               _: &Engine,
               _: Option<&str>,
               path: &str,
               position: Position)
               -> Result<Shared<rhai::Module>, Box<EvalAltResult>> {
        let message = format!("`import` isn't available here, so \"{}\" can't be loaded.", path);
        Err(Box::new(EvalAltResult::ErrorRuntime(message.into(), position)))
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
    engine.set_module_resolver(NoImports);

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
    // N-dimensional arrays: `array("heat-grid")`.
    super::array_functions::register(&mut engine);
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

/// `value` rounded to `places` after the decimal point, or before it when negative: 1234 to -2
/// places is 1200.
pub(crate) fn round_to(value: f64, places: INT) -> f64 {
    // From here on, every number is whole.
    const WHOLE: f64 = 9_007_199_254_740_992.0;
    let scale = 10f64.powi(places.unsigned_abs().min(300) as i32);
    if places < 0 {
        return (value / scale).round() * scale;
    }
    let scaled = value * scale;
    // It has no digits that far to the right.
    if scaled.abs() < WHOLE { scaled.round() / scale } else { value }
}

/// The first pieces of a numpy-like API, with elementwise array math.
fn register_helpers(engine: &mut Engine) {
    register_array_math(engine);
    // `round(x, 2)`, beside Rhai's own `round(x)`, which refuses whole numbers.
    engine.register_fn("round", |value: INT| value);
    engine.register_fn("round", |value: FLOAT, places: INT| round_to(value, places));
    engine.register_fn("round", |value: INT, places: INT| if places < 0 { round_to(value as f64, places) as INT } else { value });
    engine.register_fn("round", |values: Array, places: INT| -> Array {
        values.iter().map(|v| Dynamic::from_float(round_to(dynamic_to_f64(v), places))).collect()
    });
    // `latex()` on numbers, lists and complex numbers.
    super::rhai_latex::register(engine);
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
    fn rounds_to_a_number_of_places() {
        let runtime = LogicRuntime::default();
        for (code, expected) in [("round(2.34567, 2)", 2.35), ("round(-2.345, 1)", -2.3), ("round(2.6, 0)", 3.0),
                                 ("round(1234.5, -2)", 1200.0), ("round(1.0e300, 15)", 1e300), ("round(0.1 + 0.2, 400)", 0.1 + 0.2),
                                 ("(2.34567).round(2)", 2.35), ("round(2.6)", 3.0), ("round(7)", 7.0), ("round(7, 2)", 7.0), ("round(1250, -2)", 1300.0)]
        {
            assert_eq!(dynamic_to_f64(&runtime.eval_expression(code).unwrap()), expected, "{code}");
        }
        assert!(runtime.eval_expression("round(7, 2)").unwrap().is_int());
        assert_eq!(floats(runtime.eval_expression("round([1.234, 5], 1)").unwrap()), vec![1.2, 5.0]);
    }

    #[test]
    fn evaluates_the_last_value() {
        let runtime = LogicRuntime::default();
        let cell = runtime.register_source("1 + 2");
        let outcome = runtime.evaluate(&cell);
        assert_eq!(outcome.value.as_deref(), Some("3"));
        assert!(outcome.error.is_none());
    }

    #[test]
    fn shares_functions_between_blocks_in_both_directions() {
        let runtime = LogicRuntime::default();
        let first = "double(21)";
        let second = "fn double(x) { x * 2 }";
        let first = runtime.register_source(first);
        runtime.register_source(second);
        assert_eq!(runtime.evaluate(&first).value.as_deref(), Some("42"));
    }

    #[test]
    fn collects_printed_output() {
        let runtime = LogicRuntime::default();
        let source = "print(\"a\"); print(1 + 1); 3";
        let cell = runtime.register_source(source);
        let outcome = runtime.evaluate(&cell);
        assert_eq!(outcome.printed, vec!["a".to_string(), "2".to_string()]);
        assert_eq!(outcome.value.as_deref(), Some("3"));
    }

    #[test]
    fn stops_runaway_loops() {
        let runtime = LogicRuntime::default();
        let source = "loop { }";
        let cell = runtime.register_source(source);
        assert!(runtime.evaluate(&cell).error.is_some());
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
        let cell = runtime.register_source(source);
        assert_eq!(runtime.evaluate(&cell).value.as_deref(), Some("[3, 8, 15]"));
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

    /// A runtime with its own cache, so counts and limits aren't affected by other tests.
    fn alone() -> (LogicRuntime, Arc<StateCache>) {
        let cache = Arc::new(StateCache::new(1024 * 1024));
        (LogicRuntime::with_cache(Arc::clone(&cache)), cache)
    }

    /// What each block shows (or `!` and its error), as a note made of `sources`.
    fn notebook_with(cache: &Arc<StateCache>, sources: &[&str]) -> Vec<String> {
        let runtime = LogicRuntime::with_cache(Arc::clone(cache));
        let cells: Vec<CellHandle> = sources.iter().map(|s| runtime.register_cell(s, false)).collect();
        runtime.seal();
        cells.iter().map(|c| shown(&runtime.evaluate(c))).collect()
    }

    fn notebook(sources: &[&str]) -> Vec<String> {
        notebook_with(&Arc::new(StateCache::new(1024 * 1024)), sources)
    }

    fn shown(outcome: &LogicOutcome) -> String {
        match &outcome.error {
            Some(e) => format!("!{}", e),
            None => outcome.value.clone().unwrap_or_default(),
        }
    }

    fn runs(cache: &StateCache) -> u64 {
        cache.runs.load(std::sync::atomic::Ordering::Relaxed)
    }

    #[test]
    fn blocks_share_variables_in_order() {
        assert_eq!(notebook(&["let a = 1;", "a += 1; a", "a * 10"]), ["", "2", "20"]);
    }

    #[test]
    fn identical_blocks_each_run() {
        assert_eq!(notebook(&["let x = 0;", "x += 1; x", "x += 1; x"]), ["", "1", "2"]);
    }

    #[test]
    fn a_block_does_not_see_later_variables() {
        let shown = notebook(&["later", "let later = 1; later"]);
        assert!(shown[0].starts_with('!') && shown[0].contains("later"), "{:?}", shown);
        assert_eq!(shown[1], "1");
    }

    #[test]
    fn values_of_every_kind_pass_down() {
        assert_eq!(notebook(&["let list = [1, 2, 3];", "list.push(4); list.len()", "list.len()"])[1..], ["4", "4"]);
        assert_eq!(notebook(&["let m = #{ a: 1 };", "m.b = 2; m.len()", "m.a + m.b"])[1..], ["2", "3"]);
        let constant = notebook(&["const LIMIT = 5;", "LIMIT + 1", "LIMIT = 6; LIMIT", "LIMIT"]);
        assert_eq!((constant[1].as_str(), constant[3].as_str()), ("6", "5"));
        assert!(constant[2].starts_with('!'), "Still a constant in later blocks: {:?}", constant);
        let symbolic = notebook(&["let v = sym(\"v\");", "let f = v ** 2;", "f.diff(v).value(#{ v: 3.0 })"]);
        assert_eq!(symbolic[2], "6");
        assert_eq!(notebook(&["fn twice(v) { v * 2 }\nlet f = Fn(\"twice\");", "f.call(4)"])[1], "8");
        assert_eq!(notebook(&["let k = 3;\nlet f = |v| v * k;", "f.call(4)"])[1], "12");
    }

    #[test]
    fn a_dropped_cell_does_not_count() {
        let (runtime, _) = alone();
        let _first = runtime.register_cell("let x = 0;", false);
        drop(runtime.register_cell("x += 1;", false));
        let _second = runtime.register_cell("x += 1;", false);
        assert_eq!(runtime.eval_expression("x").unwrap().as_int().unwrap(), 1);
    }

    #[test]
    fn seal_keeps_cells_whose_handles_are_dropped() {
        let (runtime, _) = alone();
        let first = runtime.register_cell("let x = 7;", false);
        let second = runtime.register_cell("x", false);
        runtime.seal();
        drop(first);
        assert_eq!(shown(&runtime.evaluate(&second)), "7");
        assert_eq!(runtime.eval_expression("x").unwrap().as_int().unwrap(), 7);
    }

    #[test]
    fn a_late_cell_reads_final_variables_and_passes_nothing_on() {
        let (runtime, _) = alone();
        let _first = runtime.register_cell("let x = 1;", false);
        let _last = runtime.register_cell("x = 5;", false);
        runtime.seal();
        let late = runtime.register_cell("x += 1; x", false);
        assert_eq!(shown(&runtime.evaluate(&late)), "6");
        assert_eq!(shown(&runtime.evaluate(&late)), "6");
        assert_eq!(runtime.eval_expression("x").unwrap().as_int().unwrap(), 5);
    }

    #[test]
    fn private_cells_share_nothing() {
        let (runtime, _) = alone();
        let _first = runtime.register_cell("let x = 1;\nfn f() { 1 }", false);
        let reads = runtime.register_cell("x", true);
        let calls = runtime.register_cell("f()", true);
        let own = runtime.register_cell("let x = 9; let y = 2;\nfn f() { 9 }\nfn g() { 9 }\nx + f()", true);
        let after = runtime.register_cell("x + f()", false);
        runtime.seal();
        assert!(shown(&runtime.evaluate(&reads)).starts_with('!'));
        assert!(shown(&runtime.evaluate(&calls)).starts_with('!'));
        assert_eq!(shown(&runtime.evaluate(&own)), "18");
        assert_eq!(shown(&runtime.evaluate(&after)), "2");
        assert!(runtime.eval_expression("y").is_err());
        assert!(runtime.eval_expression("g()").is_err());
        let helpers = runtime.register_cell("sum(linspace(0.0, 1.0, 3)) + PI() * 0.0", true);
        assert_eq!(shown(&runtime.evaluate(&helpers)), "1.5");
    }

    #[test]
    fn a_failed_block_keeps_its_variables_for_the_next() {
        for failure in ["undefined_fn();", "loop {}"] {
            let source = format!("let a = 1;\n{}\nlet b = 2;", failure);
            let shown = notebook(&[&source, "a", "b"]);
            assert!(shown[0].starts_with('!'), "{:?}", shown);
            assert_eq!(shown[1], "1");
            assert!(shown[2].starts_with('!'), "Nothing after the failure ran: {:?}", shown);
        }
        let shown = notebook(&["let a = 1;", "let a = = 2;", "a"]);
        assert!(shown[1].contains("Couldn't read"), "{:?}", shown);
        assert_eq!(shown[2], "1");
    }

    #[test]
    fn errors_use_the_blocks_own_line_numbers() {
        let shown = notebook(&["let a = 1;\n\n\n\na", "fn f(x) {\n\n\n x }", "let b = a;\nmissing + b"]);
        assert!(shown[2].contains("line 2"), "{:?}", shown);
    }

    #[test]
    fn printed_output_stays_with_its_block() {
        let (runtime, _) = alone();
        let first = runtime.register_cell("print(\"one\");", false);
        let second = runtime.register_cell("print(\"two\");", false);
        runtime.seal();
        assert_eq!(runtime.evaluate(&first).printed, ["one"]);
        assert_eq!(runtime.evaluate(&second).printed, ["two"]);
    }

    #[test]
    fn editing_the_last_block_runs_one_cell() {
        let (_, cache) = alone();
        notebook_with(&cache, &["let a = 1;", "let b = a + 1;", "b"]);
        assert_eq!(runs(&cache), 3);
        notebook_with(&cache, &["let a = 1;", "let b = a + 1;", "b"]);
        assert_eq!(runs(&cache), 3, "Nothing changed");
        assert_eq!(notebook_with(&cache, &["let a = 1;", "let b = a + 1;", "b * 5"])[2], "10");
        assert_eq!(runs(&cache), 4);
    }

    #[test]
    fn editing_a_function_runs_every_cell() {
        let (_, cache) = alone();
        assert_eq!(notebook_with(&cache, &["let a = f();", "a", "fn f() { 1 }"])[1], "1");
        let before = runs(&cache);
        assert_eq!(notebook_with(&cache, &["let a = f();", "a", "fn f() { 2 }"])[1], "2");
        assert_eq!(runs(&cache) - before, 3);
    }

    #[test]
    fn reading_a_variable_in_a_closure_keeps_states_reusable() {
        let (_, cache) = alone();
        let first = "let a = 2; let x = [1, 2]; let y = x.map(|v| v * a);";
        assert_eq!(notebook_with(&cache, &[first, "a += 1; a", "a"])[1..], ["3", "3"]);
        let before = runs(&cache);
        assert_eq!(notebook_with(&cache, &[first, "a += 1; a", "a * 2"])[1..], ["3", "6"]);
        assert_eq!(runs(&cache) - before, 1);
    }

    #[test]
    fn a_kept_closure_that_changes_its_capture_is_repeatable() {
        let (runtime, cache) = alone();
        let sources = ["let n = 0; let next = || { n += 1; n };", "next.call()", "next.call()", "n"];
        let _cells: Vec<CellHandle> = sources.iter().map(|s| runtime.register_cell(s, false)).collect();
        for _ in 0..5 {
            assert_eq!(runtime.eval_expression("next.call()").unwrap().as_int().unwrap(), 3);
            assert_eq!(notebook_with(&cache, &sources)[1..], ["1", "2", "2"]);
        }
    }

    #[test]
    fn redefining_a_variable_does_not_grow_the_state() {
        let runtime = LogicRuntime::with_cache(Arc::new(StateCache::new(1024 * 1024)));
        for i in 0..50 {
            runtime.register_source(&format!("let x = {};", i));
        }
        let notebook = runtime.notebook();
        let scope = runtime.variables_after(&notebook, 50);
        assert_eq!(scope.0.len(), 1);
        assert_eq!(scope.0.get_value::<INT>("x"), Some(49));
    }

    #[test]
    fn results_are_right_when_nothing_fits_the_cache() {
        let sources = ["let a = [1, 2, 3];", "a.push(4); a.len()", "a.len() * 2", "fn f() { 3 }", "f() + a.len()"];
        let expected = notebook(&sources);
        for budget in [0, 200, 700] {
            let cache = Arc::new(StateCache::new(budget));
            for _ in 0..3 {
                assert_eq!(notebook_with(&cache, &sources), expected, "With {} bytes", budget);
            }
        }
    }

    #[test]
    fn a_series_of_edits_matches_starting_fresh() {
        let edits: [&[&str]; 9] = [&["let a = 1;", "a"],
                                   &["let a = 1;", "a", "a + 1"],
                                   &["let a = 2;", "a", "a + 1"],
                                   &["let a = 2;", "a += 1; a", "a + 1"],
                                   &["let a = 2;", "a += f(); a", "a + 1"],
                                   &["let a = 2;", "a += f(); a", "a + 1", "fn f() { 5 }"],
                                   &["fn f() { 5 }", "let a = 2;", "a += f(); a", "a + 1"],
                                   &["fn f() { 6 }", "a += f(); a", "a + 1"],
                                   &["let a = 1;", "a"]];
        let (_, cache) = alone();
        for note in edits {
            assert_eq!(notebook_with(&cache, note), notebook(note), "{:?}", note);
        }
    }

    #[test]
    fn importing_a_file_is_refused() {
        let folder = std::env::temp_dir().join(format!("cdrm-import-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("helpers.rhai"), "fn secret() { 42 }").unwrap();
        let source = format!("import {:?} as h;\nh::secret()", folder.join("helpers").to_string_lossy());
        let shown = notebook(&[&source, "1 + 1"]);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(shown[0].starts_with('!') && shown[0].contains("isn't a module's name"), "{:?}", shown);
        assert_eq!(shown[1], "2");
    }
}
