//! `array(…)` in `<Logic>` blocks and properties.

use std::sync::{Arc, atomic::Ordering};

use nalgebra::Complex;
use rhai::Dynamic;

use crate::{
    ecosystem::arrays::{
        nd_array::{NdArray, Values},
        array_registry::{ARRAY_CACHE_BUDGET_BYTES, invalidate_array, test_support::{set_budget, with_arrays}},
        npy::tests::made,
    },
    lang::runtime::state::ui_params::UIParams,
    parsers::conundrum::rhai::{logic_runtime::{LogicOutcome, LogicRuntime, dynamic_to_f64}, logic_state::StateCache},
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

/// Otherwise each version of an array that's saved again and again stays in memory.
#[test]
fn a_changed_or_dropped_array_isnt_held_by_old_results() {
    with_arrays(&["cube", "float64"], |_| {
        let cache = StateCache::shared();
        let keep = |name: &str| note(&cache, &[&format!("let held = array(\"{name}\"); 1")]);
        keep("cube");
        assert!(cache.reads_array("cube"));
        invalidate_array("Cube".to_string());
        assert!(!cache.reads_array("cube"));

        keep("cube");
        set_budget(200); // Its 192 bytes fit, but nothing beside it.
        keep("float64");
        assert!(cache.reads_array("float64") && !cache.reads_array("cube"));
        set_budget(ARRAY_CACHE_BUDGET_BYTES);
    });
}

/// Checks every calculation in `expected.json` of one kind against what NumPy gave.
fn matches_numpy(kind: &str) {
    const NAMES: [(&str, &str); 5] = [("c", "cube"), ("s", "signal"), ("w", "wave"), ("n", "holes"), ("e", "empty")];
    let path = format!("{}/tests/fixtures/npy/expected.json", env!("CARGO_MANIFEST_DIR"));
    let cases: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let number = |v: &serde_json::Value| -> f64 { v.as_str().unwrap().parse().unwrap() };
    let mut wrong = Vec::new();
    with_arrays(&NAMES.map(|(_, file)| file), |_| {
        let runtime = runtime(&fresh());
        for (name, file) in NAMES {
            runtime.register_source(&format!("let {name} = array(\"{file}\");"));
        }
        let cases: Vec<_> = cases.iter().filter(|case| case["test"] == kind).collect();
        assert!(!cases.is_empty());
        for case in cases {
            let code = case["code"].as_str().unwrap();
            let shape: Vec<usize> = case["shape"].as_array().unwrap().iter().map(|side| side.as_u64().unwrap() as usize).collect();
            let expected: Vec<Complex<f64>> = match &case["real"] {
                serde_json::Value::Array(values) => values.iter().map(|v| number(v).into()).collect(),
                _ => case["complex"].as_array().unwrap().iter().map(|v| Complex::new(number(&v[0]), number(&v[1]))).collect(),
            };
            let (got_shape, got) = match runtime.eval_expression(code) {
                Ok(value) => contents(&value),
                Err(problem) => {
                    wrong.push(format!("{code}: {problem}"));
                    continue;
                }
            };
            let close = |a: f64, b: f64| a == b || (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1e-3);
            let same = got.len() == expected.len() && got.iter().zip(&expected).all(|(a, b)| close(a.re, b.re) && close(a.im, b.im));
            if got_shape != shape || !same {
                wrong.push(format!("{code}: got {got_shape:?} {:?}, not {shape:?} {:?}", &got[..got.len().min(12)], &expected[..expected.len().min(12)]));
            }
        }
    });
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// The shape and values of an array or a number.
fn contents(value: &Dynamic) -> (Vec<usize>, Vec<Complex<f64>>) {
    if let Some(array) = value.read_lock::<NdArray>() {
        let values = match array.values() {
            Values::Real(v) => v.iter().map(|v| (*v).into()).collect(),
            Values::Complex(v) => v.iter().copied().collect(),
        };
        return (array.shape().to_vec(), values);
    }
    if let Some(map) = value.read_lock::<rhai::Map>() {
        return (vec![], vec![Complex::new(map["re"].as_float().unwrap(), map["im"].as_float().unwrap())]);
    }
    (vec![], vec![dynamic_to_f64(value).into()])
}

#[track_caller]
fn refuses(code: &str, parts: &[&str]) {
    let problem = shown(code);
    assert!(problem.starts_with("ERROR"), "{code}: {problem}");
    for part in parts {
        assert!(problem.contains(part), "{code}: no {part} in {problem}");
    }
}

#[test]
fn picks() {
    matches_numpy("picks");
    with_arrays(&["cube", "complex64"], |_| {
        refuses("array(\"cube\").take(2, 9)", &["9", "axis 2", "0 to 3"]);
        refuses("array(\"cube\").take(3, 0)", &["2×3×4", "0 to 2"]);
        refuses("array(\"cube\").row(0)", &["2×3×4", "`row`"]);
        refuses("array([1, 2]).column(0)", &["2-value", "`column`"]);
        refuses("let a = array([1, 2]); a[0] = 5; a", &["changed", "calculate"]);
    });
}

#[test]
fn reshapes() {
    matches_numpy("reshapes");
    refuses("array([1, 2, 3]).reshape([2, 2])", &["3 values", "2×2", "4"]);
    refuses("array([1, 2, 3]).reshape([-1, 2])", &["3 values"]);
    refuses("array([1, 2, 3]).reshape([\"a\"])", &["whole numbers"]);
}

#[test]
fn broadcasts() {
    matches_numpy("broadcasts");
    refuses("array([[1, 2, 3], [4, 5, 6]]) + array([1, 2])", &["2×3", "2-value"]);
    assert_eq!(shown("array([1, 2]) == array([1, 2])"), "true");
    assert_eq!(shown("array([1, 2]) != array([1, 3])"), "true");
}

#[test]
fn functions() {
    matches_numpy("functions");
    with_arrays(&["wave"], |_| {
        refuses("floor(array(\"wave\"))", &["complex", "`.real()`"]);
    });
}

#[test]
fn summaries() {
    matches_numpy("summaries");
    with_arrays(&["cube"], |_| {
        refuses("array(\"cube\").sum(3)", &["2×3×4", "0 to 2"]);
        refuses("array(\"cube\").cumsum()", &["`cumsum`", "`.flatten()`"]);
    });
}

#[test]
fn special_summaries() {
    matches_numpy("special_summaries");
    with_arrays(&["empty"], |_| {
        refuses("array(\"empty\").min()", &["empty"]);
        refuses("array(\"empty\").max(0)", &["empty"]);
    });
}

#[test]
fn complex_numbers() {
    matches_numpy("complex_numbers");
    with_arrays(&["wave"], |_| refuses("array(\"wave\").min()", &["Complex", "`.abs()`"]));
}

#[test]
fn converts() {
    with_arrays(&["cube", "wave"], |host| {
        assert_eq!(shown("array([[1, 2], [3, 4.5]]).to_list()"), "[[1, 2], [3, 4.5]]");
        let la = |code: &str| shown(&format!("import \"linear_algebra\" as la; {code}"));
        assert_eq!(la("array(la::matrix(array([[4, 0], [0, 2]])).inverse()).to_list()"), "[[0.25, 0], [0, 0.5]]");
        assert_eq!(la("la::matrix([[2, 0], [0, 4]]).solve(array([2, 2])).to_array()"), "[1, 0.5]");
        assert_eq!(la("array(la::vector(array([1, 2, 3]))).shape"), "[3]");
        assert_eq!(shown("import \"table\" as table; array(table::from_csv(\"v,w\\n1,2\\n3,\")[\"v\"]).to_list()"), "[1, 3]");
        assert_eq!(shown("import \"table\" as table; array(table::from_csv(\"v,w\\n1,2\\n3,\")[\"w\"]).to_list()"), "[2, NaN]");
        assert_eq!(shown("import \"stats\" as stats; stats::mean(array([1, 2, 6]))"), "3");
        assert!(la("la::matrix(array(\"cube\"))").contains("2×3×4"));
        assert!(la("la::matrix(array(\"wave\"))").contains("complex"));
        host.put("large", made(&[400, 400], &[0.0; 160_000]));
        refuses("array(\"large\").to_list()", &["100,000"]);
    });
}

#[test]
fn refuses_huge_results() {
    with_arrays(&[], |host| {
        host.put("long", made(&[1, 10_000], &[0.0; 10_000]));
        let started = std::time::Instant::now();
        refuses("let a = array(\"long\"); a + a.transpose()", &["10000×10000", "32 million"]);
        assert!(started.elapsed().as_millis() < 500);
    });
}

#[test]
fn never_changes_the_saved_array() {
    with_arrays(&["signal"], |_| {
        let blocks = ["let a = array(\"signal\"); let before = a.to_list(); let b = a[0]; b += 1; a *= 2; a -= a; b = -b; b = b.transpose(); b = round(b); 0",
                      "array(\"signal\").to_list() == before", "a.sum()"];
        assert_eq!(note(&fresh(), &blocks), ["0", "true", "0"]);
    });
}
