//! One note's modules during one compile. Every import of a name gets the same version, even if
//! the module changes meanwhile, so a note never mixes two.

use std::{collections::{BTreeMap, HashMap}, sync::Arc};

use parking_lot::Mutex;
use rhai::{Dynamic, Engine, EvalAltResult, Module, ModuleResolver, NativeCallContext, Position, Scope, Shared};

use crate::{
    ecosystem::{
        arrays::{array_registry::{get_array, missing_array_text}, nd_array::NdArray},
        datasets::dataset_registry::{RegisteredDataset, get_dataset, missing_dataset_text},
        library_cache::Found,
    },
    lang::runtime::state::ui_params::UIParams,
    ecosystem::modules::{
        builtin::{builtin, builtin_names},
        import_scanner::imports_in,
        module_name::ModulePath,
        module_registry::{Fetched, Version, fetch, hash128, keep_loaded, loaded},
    },
    parsers::conundrum::rhai::logic_runtime::build_engine,
};

const MAX_MODULES: usize = 64;
const MAX_DEPTH: usize = 16;
const MAX_SOURCE_BYTES: usize = 1024 * 1024;

pub(crate) const PLAIN_NAME: &str = "Write the module's name in quotes, like `import \"fluster/lab\" as lab;`.";

/// What something read from outside the note, and the version it saw.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Reads(BTreeMap<String, Version>);

impl Reads {
    pub fn add(&mut self, other: &Reads) {
        self.0.extend(other.0.iter().map(|(name, version)| (name.clone(), *version)));
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Version)> {
        self.0.iter()
    }

    /// Whether an array was read, ignoring case.
    pub fn has_array(&self, name: &str) -> bool {
        self.0.keys().filter_map(|read| read.strip_prefix(ARRAY)).any(|read| read.to_lowercase() == name.to_lowercase())
    }
}

/// How an import turned out.
#[derive(Clone)]
pub(crate) struct Import {
    /// The module, or why it couldn't be loaded.
    pub module: Result<Shared<Module>, String>,
    /// This module and every one it imports.
    pub reads: Reads,
    /// Covers the code of this module and every one it imports.
    key: u128,
}

#[derive(Default)]
pub(crate) struct ModuleSession {
    sources: Mutex<HashMap<String, Fetched>>,
    imports: Mutex<HashMap<String, Import>>,
    /// The datasets read so far, which like modules stay the same for the whole compile.
    datasets: Mutex<HashMap<String, (String, Option<Arc<RegisteredDataset>>)>>,
    /// The arrays read so far, or why they can't be used.
    arrays: Mutex<HashMap<String, Found<NdArray>>>,
    /// Where the host's asset library is, when it has one.
    library: Mutex<UIParams>,
}

/// Marks a dataset among [`Reads`]. No module's name has a `:`.
const DATASET: &str = "dataset:";
/// Marks an array among [`Reads`].
const ARRAY: &str = "array:";

impl ModuleSession {
    /// Whether everything in `reads` is still as it was.
    pub fn unchanged(&self, reads: &Reads) -> bool {
        reads.iter().all(|(name, version)| *version != Version::Failed && self.version(name) == *version)
    }

    fn version(&self, name: &str) -> Version {
        if let Some(dataset) = name.strip_prefix(DATASET) {
            return dataset_version(&self.dataset(dataset));
        }
        match name.strip_prefix(ARRAY) {
            Some(array) => array_version(&self.array(array)),
            None => self.source(name).version(),
        }
    }

    pub fn use_library(&self, library: UIParams) {
        *self.library.lock() = library;
    }

    /// The dataset with this name, ignoring case.
    pub fn dataset(&self, name: &str) -> Option<Arc<RegisteredDataset>> {
        let key = name.trim().to_lowercase();
        if let Some((_, known)) = self.datasets.lock().get(&key) {
            return known.clone();
        }
        let url = self.library.lock().asset_url("dataset", name);
        let found = get_dataset(name, url.as_deref());
        // Another thread may have been first; everyone uses what it found.
        self.datasets.lock().entry(key).or_insert((name.trim().to_string(), found)).1.clone()
    }

    /// The names of the datasets read, or looked for, so far.
    pub fn dataset_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.datasets.lock().values().map(|(name, _)| name.clone()).collect();
        names.sort();
        names
    }

    pub fn missing_dataset(&self, name: &str) -> String {
        missing_dataset_text(self.library.lock().asset_url("dataset", name).is_some(), name)
    }

    /// The array with this name, ignoring case. `Err` says why one that's there can't be used.
    pub fn array(&self, name: &str) -> Found<NdArray> {
        let key = name.trim().to_lowercase();
        if let Some(known) = self.arrays.lock().get(&key) {
            return known.clone();
        }
        let url = self.library.lock().asset_url("array", name);
        let found = get_array(name, url.as_deref());
        self.arrays.lock().entry(key).or_insert(found).clone()
    }

    fn source(&self, name: &str) -> Fetched {
        if let Some(known) = self.sources.lock().get(name) {
            return known.clone();
        }
        let fetched = fetch(name);
        // Another thread may have been first; everyone uses what it found.
        self.sources.lock().entry(name.to_string()).or_insert(fetched).clone()
    }

    pub fn import(&self, name: &str) -> Import {
        self.import_within(name, &mut Vec::new())
    }

    fn import_within(&self, name: &str, importing: &mut Vec<String>) -> Import {
        if let Some(position) = importing.iter().position(|n| n == name) {
            let circle: Vec<String> = importing[position..].iter().map(|n| format!("`{}`", n)).collect();
            let message = match circle.as_slice() {
                [one] => format!("{} imports itself.", one),
                many => format!("{} import each other.", many.join(" and ")),
            };
            return Import { module: Err(message),
                            reads: Reads::default(),
                            key: 0 };
        }
        if let Some(known) = self.imports.lock().get(name) {
            return known.clone();
        }
        let import = self.load(name, importing);
        self.imports.lock().entry(name.to_string()).or_insert(import).clone()
    }

    fn load(&self, name: &str, importing: &mut Vec<String>) -> Import {
        let mut reads = Reads::default();
        match ModulePath::parse(name) {
            Ok(ModulePath::BuiltIn(short)) => {
                let module = builtin(&short).ok_or_else(|| {
                                                let mut message = format!("There's no built-in module `{}`.", short);
                                                if !builtin_names().is_empty() {
                                                    message += &format!(" There's `{}`.", builtin_names().join("`, `"));
                                                }
                                                message + " Your own modules start with `fluster/`."
                                            });
                return Import { module,
                                reads,
                                key: hash128(("builtin", name)) };
            }
            Ok(ModulePath::Provided { .. }) => {}
            Err(problem) => {
                return Import { module: Err(problem),
                                reads,
                                key: 0 };
            }
        }
        let fetched = self.source(name);
        reads.0.insert(name.to_string(), fetched.version());
        let failed = |message: String, reads: Reads| Import { module: Err(message),
                                                              reads,
                                                              key: 0 };
        let source = match fetched {
            Fetched::Found { source, .. } => source,
            Fetched::Missing => return failed(format!("There's no module `{}`.", name), reads),
            Fetched::NoProvider => return failed(format!("`{}` can't be loaded here.", name), reads),
            Fetched::Failed(problem) => return failed(format!("`{}` couldn't be loaded: {}", name, problem), reads),
        };
        if source.len() > MAX_SOURCE_BYTES {
            return failed(format!("`{}` is too large. A module can have 1 MB of code.", name), reads);
        }
        if importing.len() >= MAX_DEPTH {
            return failed(format!("`{}` is imported through more than {} other modules.", name, MAX_DEPTH), reads);
        }
        if self.imports.lock().len() + importing.len() >= MAX_MODULES {
            return failed(format!("A note can use at most {} modules.", MAX_MODULES), reads);
        }

        importing.push(name.to_string());
        let mut children = HashMap::new();
        let mut keys = Vec::new();
        let mut problem = None;
        for statement in imports_in(&source) {
            let Some(path) = statement.path else {
                problem.get_or_insert(format!("`{}` has a problem: {}", name, PLAIN_NAME));
                continue;
            };
            let child = self.import_within(&path, importing);
            reads.add(&child.reads);
            keys.push(child.key);
            match child.module {
                Ok(module) => {
                    children.insert(path, module);
                }
                Err(message) => {
                    problem.get_or_insert(if message.contains("import each other") || message.contains("imports itself") {
                                              message
                                          } else {
                                              format!("`{}` needs `{}`. {}", name, path, message)
                                          });
                }
            }
        }
        importing.pop();
        if let Some(problem) = problem {
            return failed(problem, reads);
        }

        let key = hash128((name, &*source, keys));
        if let Some(module) = loaded(key) {
            return Import { module: Ok(module),
                            reads,
                            key };
        }
        let mut engine = build_engine(None);
        engine.set_module_resolver(Known(children));
        let module = engine.compile(&*source).map_err(|e| e.to_string()).and_then(|mut ast| {
                                                                            ast.set_source(name);
                                                                            Module::eval_ast_as_new(Scope::new(), &ast, &engine).map_err(|e| e.to_string())
                                                                        });
        match module {
            Ok(module) => {
                let module = Shared::new(module);
                keep_loaded(key, &module, source.len());
                Import { module: Ok(module),
                         reads,
                         key }
            }
            Err(problem) => failed(format!("`{}` has a problem: {}", name, problem), reads),
        }
    }
}

fn dataset_version(dataset: &Option<Arc<RegisteredDataset>>) -> Version {
    dataset.as_ref().map_or(Version::Missing, |d| Version::Found(d.fingerprint.into()))
}

fn array_version(array: &Found<NdArray>) -> Version {
    match array {
        Ok(Some(array)) => Version::Found(array.fingerprint().into()),
        Ok(None) => Version::Missing,
        Err(_) => Version::Failed,
    }
}

/// Lets the code on an engine read datasets and arrays, and records which it read. Kept as the engine's tag,
/// where the built-in modules find it.
#[derive(Clone, Default)]
pub(crate) struct LibraryAccess {
    session: Arc<ModuleSession>,
    reads: Arc<Mutex<Reads>>,
}

impl LibraryAccess {
    pub fn give(engine: &mut Engine, session: Arc<ModuleSession>) -> LibraryAccess {
        let access = LibraryAccess { session,
                                     reads: Arc::default() };
        engine.set_default_tag(Dynamic::from(access.clone()));
        access
    }

    /// What was read since this was last called.
    pub fn take_reads(&self) -> Reads {
        std::mem::take(&mut *self.reads.lock())
    }
}

/// A dataset, for the built-in function called with `context`.
pub(crate) fn dataset_in(context: &NativeCallContext, name: &str) -> Result<Arc<RegisteredDataset>, String> {
    let Some(access) = context.tag().and_then(|tag| tag.read_lock::<LibraryAccess>().map(|a| a.clone())) else {
        return Err(format!("`{}` can't be read here. Read datasets in a `Logic` block, or in a function that one calls.", name));
    };
    let dataset = access.session.dataset(name);
    let read = format!("{}{}", DATASET, name.trim());
    access.reads.lock().0.insert(read, dataset_version(&dataset));
    dataset.ok_or_else(|| access.session.missing_dataset(name))
}

/// A saved array, for the function called with `context`.
pub(crate) fn array_in(context: &NativeCallContext, name: &str) -> Result<NdArray, String> {
    let Some(access) = context.tag().and_then(|tag| tag.read_lock::<LibraryAccess>().map(|a| a.clone())) else {
        return Err(format!("The array `{name}` can't be loaded here. Load it in a `Logic` block, like `let a = array(\"{name}\");`, and use `a`."));
    };
    let array = access.session.array(name);
    access.reads.lock().0.insert(format!("{}{}", ARRAY, name.trim()), array_version(&array));
    array?.ok_or_else(|| missing_array_text(access.session.library.lock().asset_url("array", name).is_some(), name))
}

fn refuse(message: String, position: Position) -> Box<EvalAltResult> {
    Box::new(EvalAltResult::ErrorRuntime(message.into(), position))
}

/// Gives a module the ones it imports, loaded already.
struct Known(HashMap<String, Shared<Module>>);

impl ModuleResolver for Known {
    fn resolve(&self, _: &Engine, _: Option<&str>, path: &str, position: Position) -> Result<Shared<Module>, Box<EvalAltResult>> {
        self.0.get(path).cloned().ok_or_else(|| refuse(PLAIN_NAME.to_string(), position))
    }
}

/// Gives a note's code the modules it names. An import that wasn't found by reading the code was
/// calculated, and is refused.
pub(crate) struct SessionResolver(pub Arc<ModuleSession>);

impl ModuleResolver for SessionResolver {
    fn resolve(&self, _: &Engine, _: Option<&str>, path: &str, position: Position) -> Result<Shared<Module>, Box<EvalAltResult>> {
        let known = self.0.imports.lock().get(path).cloned();
        match known {
            Some(import) => import.module.map_err(|message| refuse(message, position)),
            None => Err(refuse(PLAIN_NAME.to_string(), position)),
        }
    }
}

/// Gives scripts outside a note (the CLI's REPL) the modules notes can import, looked up again each
/// time. A name it doesn't have is left to the resolver after it when `elsewhere` says there is one.
pub struct NoteModules {
    pub elsewhere: fn(&str) -> bool,
}

impl ModuleResolver for NoteModules {
    fn resolve(&self, _: &Engine, _: Option<&str>, path: &str, position: Position) -> Result<Shared<Module>, Box<EvalAltResult>> {
        ModuleSession::default().import(path).module.map_err(|message| {
                                                        if (self.elsewhere)(path) {
                                                            Box::new(EvalAltResult::ErrorModuleNotFound(path.to_string(), position))
                                                        } else {
                                                            // Rhai's collection of resolvers panics on any other kind of error.
                                                            let problem = refuse(message, Position::NONE);
                                                            Box::new(EvalAltResult::ErrorInModule(path.to_string(), problem, position))
                                                        }
                                                    })
    }
}

#[cfg(test)]
mod tests {
    use rhai::module_resolvers::ModuleResolversCollection;

    use super::*;

    #[test]
    fn note_modules_work_beside_another_resolver() {
        let mut engine = Engine::new();
        let mut resolvers = ModuleResolversCollection::new();
        resolvers.push(NoteModules { elsewhere: |path| path == "mine" });
        let mut others = rhai::module_resolvers::StaticModuleResolver::new();
        let mut mine = Module::new();
        mine.set_native_fn("f", || Ok(1 as rhai::INT));
        others.insert("mine", mine);
        resolvers.push(others);
        engine.set_module_resolver(resolvers);
        assert_eq!(engine.eval::<rhai::INT>("import \"test_builtin\" as t; t::answer()").unwrap(), 42);
        assert_eq!(engine.eval::<rhai::INT>("import \"mine\" as m; m::f()").unwrap(), 1);
        let problem = engine.run("import \"nothing\" as n;").unwrap_err().to_string();
        assert!(problem.contains("There's no built-in module `nothing`"), "{problem}");
    }
}
