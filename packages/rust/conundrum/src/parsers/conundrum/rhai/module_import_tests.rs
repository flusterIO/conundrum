//! `import` in `<Logic>` blocks: where an import counts, what goes wrong, and that saved results
//! never outlive the module they came from.

use std::{
    collections::HashMap,
    sync::{Arc, atomic::{AtomicU64, AtomicUsize, Ordering}},
};

use parking_lot::Mutex;

use crate::{
    ecosystem::modules::{
        module_provider::{ModuleProvider, ModuleProviderError, set_module_provider},
        module_registry::invalidate_module,
    },
    parsers::conundrum::rhai::{logic_runtime::{LogicOutcome, LogicRuntime}, logic_state::StateCache},
};

/// A provider under a name of its own, so tests can run at the same time.
struct Library {
    name: String,
    files: Mutex<HashMap<String, String>>,
    failing: Mutex<bool>,
    asked: AtomicUsize,
}

impl ModuleProvider for Library {
    fn module(&self, path: String) -> Result<Option<String>, ModuleProviderError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if *self.failing.lock() {
            return Err(ModuleProviderError::Failed { message: "the library is locked".to_string() });
        }
        Ok(self.files.lock().get(&path).cloned())
    }
}

impl Library {
    fn new(files: &[(&str, &str)]) -> Arc<Library> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let library = Arc::new(Library { name: format!("lib{}", NEXT.fetch_add(1, Ordering::SeqCst)),
                                         files: Mutex::default(),
                                         failing: Mutex::new(false),
                                         asked: AtomicUsize::new(0) });
        for (name, source) in files {
            library.files.lock().insert(name.to_string(), library.fill(source));
        }
        set_module_provider(library.name.clone(), library.clone());
        library
    }

    /// `LIB` stands for this library's name.
    fn fill(&self, source: &str) -> String {
        source.replace("LIB", &self.name)
    }

    fn save(&self, name: &str, source: &str) {
        self.files.lock().insert(name.to_string(), self.fill(source));
        invalidate_module(format!("{}/{}", self.name, name));
    }

    fn delete(&self, name: &str) {
        self.files.lock().remove(name);
        invalidate_module(format!("{}/{}", self.name, name));
    }

    /// Compiles a note with these blocks and gives what each showed.
    fn note(&self, cache: &Arc<StateCache>, blocks: &[&str]) -> Vec<LogicOutcome> {
        let runtime = LogicRuntime::with_cache(Arc::clone(cache));
        let cells: Vec<_> = blocks.iter()
                                  .map(|block| match block.strip_prefix("PRIVATE") {
                                      Some(source) => runtime.register_cell(&self.fill(source), true),
                                      None => runtime.register_cell(&self.fill(block), false),
                                  })
                                  .collect();
        runtime.seal();
        cells.iter().map(|cell| runtime.evaluate(cell)).collect()
    }

    fn shown(&self, blocks: &[&str]) -> Vec<String> {
        self.note(&fresh(), blocks).into_iter().map(text).collect()
    }
}

fn fresh() -> Arc<StateCache> {
    Arc::new(StateCache::new(1024 * 1024))
}

fn text(outcome: LogicOutcome) -> String {
    outcome.error.map(|e| format!("ERROR {e}")).or(outcome.value).unwrap_or_default()
}

const LAB: &str = "export const G = 10; fn double(x) { helper(x) * 2 } private fn helper(x) { x }";

#[test]
fn an_import_works_in_its_block_and_below() {
    let lib = Library::new(&[("lab", LAB)]);
    assert_eq!(lib.shown(&["import \"LIB/lab\" as lab; lab::double(2)", "lab::double(lab::G)", "[1, 2].map(|x| lab::double(x))"]),
               ["4", "20", "[2, 4]"]);
    let above = lib.shown(&["lab::double(1)", "import \"LIB/lab\" as lab;"]);
    assert!(above[0].starts_with("ERROR"), "{above:?}");
}

#[test]
fn functions_can_use_the_imports_of_their_block() {
    let lib = Library::new(&[("lab", LAB)]);
    assert_eq!(lib.shown(&["import \"LIB/lab\" as lab;\nfn f(x) { lab::double(x) }\nf(1)", "f(2)"]), ["2", "4"]);
    // An import inside a function goes wherever the function does, even above it.
    assert_eq!(lib.shown(&["g(3)", "fn g(x) { import \"LIB/lab\" as l; l::double(x) }"])[0], "6");
}

#[test]
fn private_blocks_import_for_themselves() {
    let lib = Library::new(&[("lab", LAB)]);
    let shown = lib.shown(&["PRIVATEimport \"LIB/lab\" as lab; lab::double(1)", "lab::double(1)"]);
    assert_eq!(shown[0], "2");
    assert!(shown[1].starts_with("ERROR"), "{shown:?}");
    let shown = lib.shown(&["import \"LIB/lab\" as lab;", "PRIVATElab::double(1)"]);
    assert!(shown[1].starts_with("ERROR"), "{shown:?}");
}

#[test]
fn an_import_in_braces_stays_there() {
    let lib = Library::new(&[("lab", LAB)]);
    let shown = lib.shown(&["if true { import \"LIB/lab\" as lab; print(lab::G); }", "lab::G"]);
    assert_eq!(shown[0], "");
    assert!(shown[1].starts_with("ERROR"), "{shown:?}");
}

#[test]
fn the_latest_import_of_an_alias_wins_below_it() {
    let lib = Library::new(&[("a", "fn who() { \"a\" }"), ("b", "fn who() { \"b\" }"), ("broken", "fn (")]);
    assert_eq!(lib.shown(&["import \"LIB/a\" as m;", "m::who()", "import \"LIB/b\" as m;", "m::who()"]), ["", "a", "", "b"]);
    // Code below must not quietly get the older module.
    let shown = lib.shown(&["import \"LIB/a\" as m;", "import \"LIB/broken\" as m;", "m::who()", "1 + 1"]);
    assert!(shown[2].starts_with("ERROR"), "{shown:?}");
    assert_eq!(shown[3], "2");
}

#[test]
fn modules_see_only_what_they_are_given() {
    let lib = Library::new(&[("peek", "fn f() { secret }"), ("own", "let hidden = 1; export const SHOWN = hidden + 1; fn f(x) { sin(x) }")]);
    let shown = lib.shown(&["let secret = 5; import \"LIB/peek\" as p; p::f()"]);
    assert!(shown[0].starts_with("ERROR"), "{shown:?}");
    let shown = lib.shown(&["import \"LIB/own\" as o; [o::SHOWN, o::f(0.0)]", "hidden"]);
    assert_eq!(shown[0], "[2, 0]");
    assert!(shown[1].starts_with("ERROR"), "{shown:?}");
}

#[test]
fn modules_can_import_modules() {
    let lib = Library::new(&[("a", "import \"LIB/b\" as b; fn f(x) { b::g(x) + 1 }"),
                             ("b", "import \"test_builtin\" as t; fn g(x) { x * t::answer() }"),
                             ("inner", "fn f() { import \"LIB/b\" as b; b::g(1) }")]);
    assert_eq!(lib.shown(&["import \"LIB/a\" as a; a::f(1)", "import \"LIB/inner\" as i; i::f()"]), ["43", "42"]);
}

#[test]
fn each_problem_says_what_is_wrong() {
    let lib = Library::new(&[("broken", "let x = 1;\nfn f( {"), ("fails", "throw \"no\""), ("a", "import \"LIB/b\" as b;"),
                             ("b", "import \"LIB/a\" as a;"), ("self_import", "import \"LIB/self_import\" as s;"),
                             ("needs", "import \"LIB/gone\" as g;"), ("calculated", "let n = \"x\"; import n as g;"),
                             ("endless", "loop {}")]);
    for (block, expected) in [("import \"LIB/gone\" as g;", "There's no module `LIB/gone`"),
                              ("import \"tabel\" as t;", "There's no built-in module `tabel`"),
                              ("import \"nobody/lab\" as t;", "`nobody/lab` can't be loaded here"),
                              ("import \"LIB/broken\" as g;", "`LIB/broken` has a problem"),
                              ("import \"LIB/broken\" as g;", "line 2"),
                              ("import \"LIB/fails\" as g;", "`LIB/fails` has a problem"),
                              ("import \"LIB/a\" as g;", "`LIB/a` and `LIB/b` import each other"),
                              ("import \"LIB/self_import\" as g;", "`LIB/self_import` imports itself"),
                              ("import \"LIB/needs\" as g;", "`LIB/needs` needs `LIB/gone`. There's no module"),
                              ("import \"LIB/calculated\" as g;", "in quotes"),
                              ("import \"LIB/endless\" as g;", "`LIB/endless` has a problem"),
                              ("let n = \"LIB/a\"; import n as g;", "in quotes"),
                              ("import \"../secrets\" as g;", "isn't a module's name"),
                              ("import \"/etc/x\" as g;", "isn't a module's name")]
    {
        let shown = lib.shown(&[block, "1 + 1"]);
        assert!(shown[0].starts_with("ERROR") && shown[0].contains(&lib.fill(expected)), "{block}: {}", shown[0]);
        assert_eq!(shown[1], "2", "the rest of the note after {block}");
    }
    *lib.failing.lock() = true;
    invalidate_module(format!("{}/a", lib.name));
    assert!(lib.shown(&["import \"LIB/fails2\" as g;"])[0].contains("the library is locked"));
}

#[test]
fn saved_results_follow_every_change_to_a_module() {
    let lib = Library::new(&[("a", "import \"LIB/b\" as b; fn f(x) { b::g(x) }"), ("b", "fn g(x) { x + 1 }")]);
    let cache = fresh();
    let note = ["import \"LIB/a\" as a; let y = a::f(1); y", "y * 10", "let z = 5; z"];
    let check = |step: &str| {
        let kept: Vec<String> = lib.note(&cache, &note).into_iter().map(text).collect();
        assert_eq!(kept, lib.shown(&note), "after {step}");
        kept
    };
    assert_eq!(check("the first compile"), ["2", "20", "5"]);
    lib.save("b", "fn g(x) { x + 2 }");
    assert_eq!(check("changing a module's module"), ["3", "30", "5"]);
    lib.save("a", "fn f(x) { x * 100 }");
    assert_eq!(check("changing the module"), ["100", "1000", "5"]);
    lib.delete("a");
    assert!(check("deleting it")[0].contains("There's no module"));
    lib.save("a", "fn f(x) { x }");
    assert_eq!(check("adding it again"), ["1", "10", "5"]);
    lib.save("a", "fn f(");
    assert!(check("breaking it")[0].contains("has a problem"));
    *lib.failing.lock() = true;
    invalidate_module(format!("{}/a", lib.name));
    assert!(check("the library failing")[0].contains("locked"));
    *lib.failing.lock() = false;
    assert!(check("the library working again")[0].contains("has a problem"));
}

#[test]
fn an_unchanged_note_runs_nothing_and_asks_for_nothing() {
    let lib = Library::new(&[("lab", LAB)]);
    let cache = fresh();
    let note = ["import \"LIB/lab\" as lab; lab::double(1)", "lab::double(2)"];
    lib.note(&cache, &note);
    let (runs, asked) = (cache.runs.load(Ordering::SeqCst), lib.asked.load(Ordering::SeqCst));
    assert_eq!((runs, asked), (2, 1));
    lib.note(&cache, &note);
    assert_eq!(cache.runs.load(Ordering::SeqCst), runs);
}

#[test]
fn one_compile_sees_one_version() {
    let lib = Library::new(&[("lab", "fn v() { 1 }")]);
    let runtime = LogicRuntime::with_cache(fresh());
    let first = runtime.register_cell(&lib.fill("import \"LIB/lab\" as a; a::v()"), false);
    assert_eq!(runtime.eval_expression("a::v()").unwrap().as_int().unwrap(), 1);
    lib.save("lab", "fn v() { 2 }");
    let second = runtime.register_cell(&lib.fill("import \"LIB/lab\" as b; b::v()"), false);
    runtime.seal();
    assert_eq!(text(runtime.evaluate(&first)), "1");
    assert_eq!(text(runtime.evaluate(&second)), "1");
}

#[test]
fn properties_and_plots_use_imports() {
    let lib = Library::new(&[("lab", LAB)]);
    let runtime = LogicRuntime::with_cache(fresh());
    let before = runtime.fingerprint();
    assert!(runtime.eval_expression("lab::double(4)").is_err());
    let _cell = runtime.register_cell(&lib.fill("import \"LIB/lab\" as lab;"), false);
    assert_eq!(runtime.eval_expression("lab::double(4)").unwrap().as_int().unwrap(), 8);
    let compiled = runtime.compile_with_library("fn plot(x) { lab::double(x) }").unwrap();
    assert_eq!(compiled.call_f64("plot", 1.5), 3.0);
    runtime.seal();
    let with_import = runtime.fingerprint();
    assert_ne!(before, with_import);

    lib.save("lab", "fn double(x) { x * 20 }");
    let changed = LogicRuntime::with_cache(fresh());
    let _cell = changed.register_cell(&lib.fill("import \"LIB/lab\" as lab;"), false);
    changed.seal();
    assert_ne!(with_import, changed.fingerprint(), "plots would keep the old module's curve");
}

#[test]
fn a_note_without_imports_asks_no_provider() {
    let lib = Library::new(&[("lab", LAB)]);
    lib.shown(&["let x = 1; // import \"LIB/lab\" as lab;", "x + 1", "fn f() { \"import\" }"]);
    assert_eq!(lib.asked.load(Ordering::SeqCst), 0);
}

#[test]
fn many_notes_at_once_while_a_module_changes() {
    let lib = Library::new(&[("lab", "fn v() { 0 }")]);
    let cache = fresh();
    std::thread::scope(|scope| {
        for _ in 0..32 {
            scope.spawn(|| {
                for _ in 0..10 {
                    let shown: Vec<String> = lib.note(&cache, &["import \"LIB/lab\" as a; let x = a::v(); x", "x == a::v()"])
                                                .into_iter()
                                                .map(text)
                                                .collect();
                    assert_eq!(shown[1], "true", "a note mixed two versions: {shown:?}");
                }
            });
        }
        scope.spawn(|| {
            for version in 1..=50 {
                lib.save("lab", &format!("fn v() {{ {version} }}"));
            }
        });
    });
    let last = lib.note(&cache, &["import \"LIB/lab\" as a; let x = a::v(); x", "x == a::v()"]);
    assert_eq!(text(last[0].clone()), "50");
}
