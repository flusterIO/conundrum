//! `array(…)` in `<Logic>` blocks and properties.

use std::sync::{Arc, atomic::Ordering};

use crate::{
    ecosystem::arrays::{
        array_registry::{invalidate_array, test_support::with_arrays},
        npy::tests::made,
    },
    lang::runtime::state::ui_params::UIParams,
    parsers::conundrum::rhai::{logic_runtime::{LogicOutcome, LogicRuntime}, logic_state::StateCache},
};

fn fresh() -> Arc<StateCache> {
    Arc::new(StateCache::new(1024 * 1024))
}

fn runtime(cache: &Arc<StateCache>) -> LogicRuntime {
    let runtime = LogicRuntime::with_cache(Arc::clone(cache));
    runtime.use_library(&UIParams { asset_base_url: Some("fluster-asset://".to_string()),
                                    ..Default::default() });
    runtime
}

fn text(outcome: LogicOutcome) -> String {
    outcome.error.map(|e| format!("ERROR {e}")).or(outcome.value).unwrap_or_default()
}

/// Compiles a note with these blocks and gives what each showed.
fn note(cache: &Arc<StateCache>, blocks: &[&str]) -> Vec<String> {
    let runtime = runtime(cache);
    let cells: Vec<_> = blocks.iter().map(|block| runtime.register_cell(block, false)).collect();
    runtime.seal();
    cells.iter().map(|cell| text(runtime.evaluate(cell))).collect()
}

fn shown(code: &str) -> String {
    note(&fresh(), &[code]).remove(0)
}

#[test]
fn loads_by_name() {
    with_arrays(&["cube", "complex64"], |_| {
        assert_eq!(shown("array(\"cube\").shape"), "[2, 3, 4]");
        assert_eq!(shown("let a = array(\"cube\"); [a[1][2][3], a[-1][-1][-1]]"), "[23, 23]");
        assert_eq!(shown("array(\"complex64\")[1][2]"), "#{im: 0, re: 5}");
        let outside = shown("array(\"cube\")[2]");
        assert!(outside.contains("ERROR") && outside.contains('2') && outside.contains("0 to 1"), "{outside}");
        assert!(shown("array(\"cube\")[0][0][0][0]").starts_with("ERROR"));
    });
}

#[test]
fn works_in_a_property_without_logic() {
    with_arrays(&["cube"], |_| {
        let runtime = runtime(&fresh());
        assert_eq!(runtime.eval_expression("array(\"cube\")[0][0][1]").unwrap().as_float().unwrap(), 1.0);
    });
}

#[test]
fn makes_one_from_lists() {
    assert_eq!(shown("array([[1, 2], [3, 4]]).shape"), "[2, 2]");
    assert_eq!(shown("array([1, 2.5, true])[1]"), "2.5");
    assert_eq!(shown("array([#{re: 1, im: 2}, 3])[0]"), "#{im: 2, re: 1}");
    assert_eq!(shown("array([[], []]).shape"), "[2, 0]");
    let uneven = shown("array([[1], [2, 3]])");
    assert!(uneven.starts_with("ERROR") && uneven.contains("1 and 2"), "{uneven}");
    for wrong in ["array([\"a\"])", "array([[1], 2])", "array([1, [2]])"] {
        assert!(shown(wrong).starts_with("ERROR"), "{wrong}");
    }
}

#[test]
fn reruns_when_the_array_changes() {
    with_arrays(&["scalar"], |host| {
        let cache = fresh();
        host.put("grid", made(&[2], &[1.0, 2.0]));
        // The second block reads it through the first; the third doesn't use it.
        let blocks = ["let g = array(\"grid\"); g[0]", "g[1]", "array(\"nothing\")"];
        let first = note(&cache, &blocks);
        assert_eq!(first[..2], ["1", "2"]);
        let runs = cache.runs.load(Ordering::Relaxed);
        note(&cache, &blocks);
        assert_eq!(cache.runs.load(Ordering::Relaxed), runs, "nothing changed");
        host.put("grid", made(&[2], &[1.0, 5.0]));
        invalidate_array("grid".to_string());
        assert_eq!(note(&cache, &blocks)[..2], ["1", "5"]);
        host.put("nothing", made(&[1], &[7.0]));
        assert!(note(&cache, &blocks)[2].contains("7"));
    });
}

#[test]
fn a_missing_array_says_so() {
    with_arrays(&["object"], |_| {
        let missing = shown("array(\"heat-grid\")");
        assert!(missing.contains("heat-grid") && missing.contains("Python") && missing.contains("Assets"), "{missing}");
        assert!(shown("array(\"object\")").contains("numbers"));
        let plot = runtime(&fresh());
        let functions = plot.compile_with_library("fn f(x) { array(\"object\")[0] * x }").unwrap();
        let problem = functions.try_call_f64("f", 1.0).unwrap_err();
        assert!(problem.contains("`Logic` block"), "{problem}");
    });
}

#[test]
fn shows_its_shape_and_a_corner() {
    with_arrays(&["cube", "scalar", "empty"], |host| {
        host.put("grid", made(&[100, 100], &(0..10_000).map(f64::from).collect::<Vec<_>>()));
        let grid = shown("array(\"grid\")");
        assert!(grid.starts_with("100×100 array\n[[0, 1, 2,") && grid.contains("[100, 101,") && grid.len() < 2000, "{grid}");
        assert_eq!(shown("array([[1, 2], [3, 4.5]])"), "2×2 array\n[[1, 2],\n [3, 4.5]]");
        assert_eq!(shown("array([1, 2])"), "2-value array\n[1, 2]");
        assert!(shown("array(\"cube\")").starts_with("2×3×4 array, starting with\n[[0, 1, 2, 3],"));
        assert_eq!(shown("array(\"scalar\")"), "0-dimensional array\n7.5");
        assert_eq!(shown("array(\"empty\")"), "0×3 array");
        assert_eq!(shown("[array(\"grid\"), 1]"), "[100×100 array, 1]");
        assert_eq!(shown("`${array(\"grid\")}`"), "100×100 array");
    });
}

#[test]
fn a_saved_array_doesnt_fill_the_cache() {
    with_arrays(&["cube"], |host| {
        // 80 KB, in a cache of 10 KB.
        host.put("grid", made(&[100, 100], &[1.0; 10_000]));
        let cache = Arc::new(StateCache::new(10_000));
        let blocks = ["let g = array(\"grid\"); 1"];
        assert_eq!(note(&cache, &blocks), ["1"]);
        let runs = cache.runs.load(Ordering::Relaxed);
        note(&cache, &blocks);
        assert_eq!(cache.runs.load(Ordering::Relaxed), runs);
    });
}
