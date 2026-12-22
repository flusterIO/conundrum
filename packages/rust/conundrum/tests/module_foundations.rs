//! What Conundrum's modules rely on Rhai and Polars to do. None of it is promised by their
//! documentation, so an upgrade that changes it should fail here first.

#![cfg(not(target_arch = "wasm32"))]

use polars::{prelude::*, sql::SQLContext};
use rhai::{Array, Dynamic, Engine, FnNamespace, FuncRegistration, INT, Module, Scope, Shared};

/// Stands in for a table: a value from a module, with methods, an indexer and operators.
#[derive(Clone, Debug, PartialEq)]
struct Numbers(Vec<INT>);

fn numbers_module() -> Shared<Module> {
    let mut module = Module::new();
    module.set_native_fn("make", |a: INT, b: INT| Ok(Numbers(vec![a, b])));
    let global = |name: &str| FuncRegistration::new(name).with_namespace(FnNamespace::Global);
    global("head").set_into_module(&mut module, |n: &mut Numbers, count: INT| Numbers(n.0[..count as usize].to_vec()));
    global("+").set_into_module(&mut module, |a: Numbers, b: Numbers| {
                   Numbers(a.0.iter().zip(&b.0).map(|(x, y)| x + y).collect())
               });
    global("==").set_into_module(&mut module, |a: Numbers, b: Numbers| -> Array {
                    a.0.iter().zip(&b.0).map(|(x, y)| Dynamic::from_bool(x == y)).collect()
                });
    global("==").set_into_module(&mut module, |a: Numbers, b: INT| -> Array {
                    a.0.iter().map(|x| Dynamic::from_bool(*x == b)).collect()
                });
    FuncRegistration::new_index_getter().with_namespace(FnNamespace::Global)
                                        .set_into_module(&mut module, |n: &mut Numbers, i: INT| n.0[i as usize]);
    FuncRegistration::new_index_setter().with_namespace(FnNamespace::Global)
                                        .set_into_module(&mut module, |n: &mut Numbers, i: INT, v: INT| {
                                            n.0[i as usize] = v;
                                        });
    module.build_index();
    module.into()
}

/// A later block: the alias is a static module, and nothing is imported in the script.
fn later_block(module: &Shared<Module>) -> Engine {
    let mut engine = Engine::new();
    engine.register_static_module("n", module.clone());
    engine
}

const METHODS: [(&str, &str); 6] = [("method", "v.head(1) == v.head(1)"),
                                    ("indexer", "v[0] == 1"),
                                    ("index assignment", "v[0] = 9; v[0] == 9"),
                                    ("operator", "(v + v)[1] == 4"),
                                    ("equal to its own type", "let same = v == v; type_of(same) == \"array\""),
                                    ("equal to a number", "let same = v == 1; type_of(same) == \"array\"")];

fn check_methods(engine: &Engine, label: &str) -> Vec<String> {
    let mut failed = vec![];
    for (name, script) in METHODS {
        let mut scope = Scope::new();
        scope.push("v", Numbers(vec![1, 2]));
        // `==` between tables gives an array, so the method check compares differently.
        let script = if name == "method" { "type_of(v.head(1)) == type_of(v)" } else { script };
        match engine.eval_with_scope::<bool>(&mut scope, script) {
            Ok(true) => {}
            other => failed.push(format!("{label}, {name}: {other:?}")),
        }
    }
    failed
}

#[test]
fn a_static_module_carries_an_alias_into_later_scripts() {
    let engine = later_block(&numbers_module());
    assert_eq!(engine.eval::<Numbers>("n::make(1, 2)").unwrap(), Numbers(vec![1, 2]));
    assert_eq!(engine.eval::<Numbers>("fn f() { n::make(3, 4) } f()").unwrap(), Numbers(vec![3, 4]));
    assert_eq!(engine.eval::<Numbers>("[1].map(|x| n::make(x, 4))[0]").unwrap(), Numbers(vec![1, 4]));
}

#[test]
fn an_import_in_the_script_wins_over_a_static_module() {
    let mut engine = later_block(&numbers_module());
    let mut other = Module::new();
    other.set_native_fn("make", |_: INT, _: INT| Ok(7 as INT));
    let mut resolver = rhai::module_resolvers::StaticModuleResolver::new();
    resolver.insert("other", other);
    engine.set_module_resolver(resolver);
    assert_eq!(engine.eval::<INT>("import \"other\" as n; n::make(1, 2)").unwrap(), 7);
}

#[test]
fn types_from_an_imported_module_have_their_methods() {
    let mut engine = Engine::new();
    engine.register_static_module("n", numbers_module());
    let failed = check_methods(&engine, "static module");
    // Static modules may not offer methods; registering the module globally must.
    println!("static module only: {failed:#?}");
    engine.register_global_module(numbers_module());
    let failed = check_methods(&engine, "global module");
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn changing_a_copied_value_leaves_the_original() {
    let mut engine = later_block(&numbers_module());
    engine.register_global_module(numbers_module());
    let mut first = Scope::new();
    first.push("v", Numbers(vec![1, 2]));
    let mut second = first.clone();
    engine.run_with_scope(&mut second, "v[0] = 9;").unwrap();
    assert_eq!(first.get_value::<Numbers>("v").unwrap(), Numbers(vec![1, 2]));
    assert_eq!(second.get_value::<Numbers>("v").unwrap(), Numbers(vec![9, 2]));
}

fn reads_files(plan: &DslPlan) -> bool {
    plan.into_iter().any(|node| !matches!(node, DslPlan::DataFrameScan { .. }) && matches!(node, DslPlan::Scan { .. }))
}

#[test]
fn a_query_plan_shows_files_it_would_read() {
    let file = std::env::temp_dir().join(format!("module-foundations-{}.csv", std::process::id()));
    std::fs::write(&file, "secret\n42\n").unwrap();
    let path = file.to_str().unwrap();
    let mut context = SQLContext::new();
    context.register("self", df!("secret" => [1, 2]).unwrap().lazy());

    let plain = context.execute("SELECT * FROM self WHERE secret > 1").unwrap();
    assert!(!reads_files(&plain.logical_plan));

    let mut shown = 0;
    for query in [format!("SELECT * FROM read_csv('{path}')"),
                  format!("WITH a AS (SELECT * FROM read_csv('{path}')) SELECT * FROM a"),
                  format!("SELECT * FROM self JOIN read_csv('{path}') AS b USING (secret)"),
                  format!("SELECT * FROM self UNION ALL SELECT * FROM read_csv('{path}')"),
                  format!("SELECT * FROM (SELECT * FROM read_csv('{path}')) AS b"),
                  format!("SELECT * FROM self WHERE secret IN (SELECT secret FROM read_csv('{path}'))")] {
        match context.execute(&query) {
            Ok(frame) => {
                assert!(reads_files(&frame.logical_plan), "not seen: {query}");
                shown += 1;
            }
            Err(error) => println!("refused by Polars: {query}: {error}"),
        }
    }
    std::fs::remove_file(&file).ok();
    assert!(shown > 0, "no query read the file, so this proves nothing");
}
