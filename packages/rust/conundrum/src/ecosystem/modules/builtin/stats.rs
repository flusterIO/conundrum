//! `import "stats" as stats;`: statistics in `<Logic>` blocks. Works in the browser build too.
//!
//! Every function takes a list or a table's column. Missing values are left out, and in functions of
//! two lists the whole pair is. Functions that give a value for each one they're given keep the
//! gaps, so the result still lines up with the table it came from. Nothing here is random.

pub mod distribution;

use rhai::{Array, Dynamic, EvalAltResult, FnNamespace, FuncRegistration, INT, Map, Module, Position, Shared};

use distribution::Distribution;

use crate::parsers::conundrum::rhai::{rhai_latex::number_latex, rhai_value_format::format_float};

type Outcome<T> = Result<T, Box<EvalAltResult>>;

const MAX_BINS: INT = 1_000;

fn fail<T>(message: impl Into<String>) -> Outcome<T> {
    Err(Box::new(EvalAltResult::ErrorRuntime(Dynamic::from(message.into()), Position::NONE)))
}

fn number(value: &Dynamic) -> Option<f64> {
    value.as_float().ok().or_else(|| value.as_int().ok().map(|i| i as f64))
}

/// The numbers given, with gaps where they're missing.
fn with_gaps(value: &Dynamic) -> Outcome<Vec<Option<f64>>> {
    if let Some(array) = value.read_lock::<crate::ecosystem::arrays::nd_array::NdArray>() {
        return Ok(array.list().or_else(fail)?.into_iter().map(|v| (!v.is_nan()).then_some(v)).collect());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(column) = value.read_lock::<super::table::TableColumn>() {
        return column.numbers().or_else(fail);
    }
    let Some(list) = value.read_lock::<Array>() else {
        return fail(format!("This needs a list of numbers or a column, not {}.", value.type_name()));
    };
    list.iter()
        .map(|v| match number(v) {
            Some(n) => Ok(Some(n).filter(|n| !n.is_nan())),
            None if v.is_unit() => Ok(None),
            None => fail(format!("This needs numbers, but the list has {}.", v.type_name())),
        })
        .collect()
}

/// The numbers given, without gaps. `work` needs at least `least` of them.
fn numbers(value: &Dynamic, least: usize, work: &str) -> Outcome<Vec<f64>> {
    let values: Vec<f64> = with_gaps(value)?.into_iter().flatten().collect();
    enough(values.len(), least, work)?;
    if values.iter().any(|v| v.is_infinite()) {
        return fail(format!("`{}` can't use an infinite value.", work));
    }
    Ok(values)
}

fn enough(count: usize, least: usize, work: &str) -> Outcome<()> {
    if count < least {
        return fail(format!("`{}` needs at least {} value{}, but there {}.",
                            work,
                            least,
                            if least == 1 { "" } else { "s" },
                            match count {
                                0 => "are none".to_string(),
                                1 => "is 1".to_string(),
                                n => format!("are {}", n),
                            }));
    }
    Ok(())
}

/// The pairs where neither value is missing.
fn pairs(x: &Dynamic, y: &Dynamic, least: usize, work: &str) -> Outcome<(Vec<f64>, Vec<f64>)> {
    let (x, y) = (with_gaps(x)?, with_gaps(y)?);
    if x.len() != y.len() {
        return fail(format!("`{}` needs two lists of the same length, not {} and {}.", work, x.len(), y.len()));
    }
    let both: (Vec<f64>, Vec<f64>) = x.into_iter().zip(y).filter_map(|(x, y)| Some((x?, y?))).unzip();
    enough(both.0.len(), least, work)?;
    if both.0.iter().chain(&both.1).any(|v| v.is_infinite()) {
        return fail(format!("`{}` can't use an infinite value.", work));
    }
    Ok(both)
}

/// `values` as the kind of list `given` was.
fn like(given: &Dynamic, values: Vec<Option<f64>>) -> Dynamic {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(column) = given.read_lock::<super::table::TableColumn>() {
        return Dynamic::from(column.with_numbers(values));
    }
    let _ = given;
    values.into_iter().map(optional).collect::<Array>().into()
}

fn optional(value: Option<f64>) -> Dynamic {
    value.filter(|v| !v.is_nan()).map_or(Dynamic::UNIT, Dynamic::from_float)
}

fn map(entries: impl IntoIterator<Item = (&'static str, Dynamic)>) -> Map {
    entries.into_iter().map(|(name, value)| (name.into(), value)).collect()
}

/// The mean, with the rounding of the first pass taken out by a second.
fn mean(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let first = values.iter().map(|v| v / n).sum::<f64>();
    first + values.iter().map(|v| (v - first) / n).sum::<f64>()
}

/// The sum of `(x - mean of x) * (y - mean of y)`.
fn spread(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    x.iter().zip(y).map(|(x, y)| (x - mx) * (y - my)).sum()
}

/// For a sample: divided by n − 1.
fn variance(values: &[f64]) -> f64 {
    spread(values, values) / (values.len() as f64 - 1.0)
}

fn all_same(values: &[f64]) -> bool {
    values.iter().all(|v| *v == values[0])
}

fn sorted(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    values
}

/// Between the two nearest values, as R, NumPy and Excel do.
fn quantile(sorted: &[f64], p: f64) -> f64 {
    let place = p * (sorted.len() - 1) as f64;
    let below = place.floor() as usize;
    let above = (below + 1).min(sorted.len() - 1);
    sorted[below] + (place - below as f64) * (sorted[above] - sorted[below])
}

fn probability(value: &Dynamic, name: &str) -> Outcome<f64> {
    match number(value) {
        Some(p) if (0.0..=1.0).contains(&p) => Ok(p),
        _ => fail(format!("{} must be a number from 0 to 1, not {}.", name, value)),
    }
}

/// The most common value, and the smallest of several that are equally common.
fn mode(sorted: &[f64]) -> f64 {
    let mut best = (0, sorted[0]);
    for run in sorted.chunk_by(|a, b| a == b) {
        if run.len() > best.0 {
            best = (run.len(), run[0]);
        }
    }
    best.1
}

/// The mean of `((x - mean) / spread)` to a power, where the spread divides by n.
fn moment(values: &[f64], power: i32) -> f64 {
    let (m, n) = (mean(values), values.len() as f64);
    let deviation = (spread(values, values) / n).sqrt();
    values.iter().map(|v| ((v - m) / deviation).powi(power)).sum::<f64>() / n
}

/// Places from 1, where equal values share the middle of theirs.
fn ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
    let mut ranks = vec![0.0; values.len()];
    let mut before = 0;
    for run in order.chunk_by(|a, b| values[*a] == values[*b]) {
        let shared = before as f64 + (run.len() as f64 + 1.0) / 2.0;
        run.iter().for_each(|i| ranks[*i] = shared);
        before += run.len();
    }
    ranks
}

fn correlation(x: &[f64], y: &[f64], work: &str) -> Outcome<f64> {
    if all_same(x) || all_same(y) {
        return fail(format!("`{}` needs values that vary, but one of the lists has the same value throughout.", work));
    }
    Ok((spread(x, y) / (spread(x, x).sqrt() * spread(y, y).sqrt())).clamp(-1.0, 1.0))
}

fn test_result(statistic: f64, p_value: f64, df: f64) -> Map {
    map([("statistic", statistic.into()), ("p_value", p_value.into()), ("df", df.into())])
}

/// How likely a t at least this far from 0 is, on either side.
fn two_sided(t: f64, df: f64) -> f64 {
    (2.0 * Distribution::StudentT { df }.upper(t.abs())).min(1.0)
}

fn one_sample(values: &[f64], expected: f64) -> Outcome<Map> {
    if all_same(values) {
        return fail("A t-test needs values that vary, but these are all the same.");
    }
    let n = values.len() as f64;
    let t = (mean(values) - expected) / (variance(values) / n).sqrt();
    Ok(test_result(t, two_sided(t, n - 1.0), n - 1.0))
}

/// Welch's test, which doesn't need the two spreads to be equal.
fn welch(x: &[f64], y: &[f64]) -> Outcome<Map> {
    if all_same(x) && all_same(y) {
        return fail("A t-test needs values that vary, but each list has the same value throughout.");
    }
    let (a, b) = (variance(x) / x.len() as f64, variance(y) / y.len() as f64);
    let t = (mean(x) - mean(y)) / (a + b).sqrt();
    // Shares of the total, so tiny spreads don't vanish when squared.
    let (p, q) = (a / (a + b), b / (a + b));
    let df = 1.0 / (p * p / (x.len() as f64 - 1.0) + q * q / (y.len() as f64 - 1.0));
    Ok(test_result(t, two_sided(t, df), df))
}

fn anova(groups: &Array) -> Outcome<Map> {
    if groups.len() < 2 {
        return fail("`anova` needs a list of at least 2 groups, like `stats::anova([a, b, c])`.");
    }
    let groups = groups.iter().map(|g| numbers(g, 1, "anova")).collect::<Outcome<Vec<_>>>()?;
    let all: Vec<f64> = groups.iter().flatten().copied().collect();
    let (between, within) = (groups.len() as f64 - 1.0, all.len() as f64 - groups.len() as f64);
    if within < 1.0 {
        return fail("`anova` needs at least one group with 2 values or more.");
    }
    if groups.iter().all(|g| all_same(g)) {
        return fail("`anova` needs values that vary, but each group has the same value throughout.");
    }
    let middle = mean(&all);
    let explained: f64 = groups.iter().map(|g| g.len() as f64 * (mean(g) - middle).powi(2)).sum();
    let left: f64 = groups.iter().map(|g| spread(g, g)).sum();
    let f = (explained / between) / (left / within);
    let mut result = test_result(f, Distribution::F { df1: between, df2: within }.upper(f), between);
    result.insert("df_within".into(), within.into());
    Ok(result)
}

fn chi_square(observed: &Dynamic, expected: &Dynamic) -> Outcome<Map> {
    let (observed, expected) = pairs(observed, expected, 2, "chi_square")?;
    if observed.iter().any(|v| *v < 0.0) || expected.iter().any(|v| *v <= 0.0) {
        return fail("`chi_square` needs counts: none below 0, and every expected one above 0.");
    }
    let (seen, wanted) = (observed.iter().sum::<f64>(), expected.iter().sum::<f64>());
    if (seen - wanted).abs() > 1e-8 * wanted {
        return fail(format!("`chi_square` needs both lists to have the same total, but the observed counts add up to {} and the expected ones to {}.", seen, wanted));
    }
    let statistic = observed.iter().zip(&expected).map(|(o, e)| (o - e).powi(2) / e).sum();
    let df = observed.len() as f64 - 1.0;
    Ok(test_result(statistic, Distribution::ChiSquared { df }.upper(statistic), df))
}

fn confidence_interval(values: &[f64], level: f64) -> Outcome<Map> {
    if level <= 0.0 || level >= 1.0 {
        return fail(format!("The confidence level must be between 0 and 1, like 0.95, not {}.", level));
    }
    let n = values.len() as f64;
    let middle = mean(values);
    let margin = Distribution::StudentT { df: n - 1.0 }.quantile((1.0 + level) / 2.0) * (variance(values) / n).sqrt();
    Ok(map([("mean", middle.into()), ("low", (middle - margin).into()), ("high", (middle + margin).into()), ("margin", margin.into())]))
}

fn histogram(values: &[f64], bins: INT) -> Outcome<Map> {
    if !(1..=MAX_BINS).contains(&bins) {
        return fail(format!("`histogram` can have 1 to {} bins, not {}.", MAX_BINS, bins));
    }
    let (mut low, mut high) = values.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    if low == high {
        (low, high) = (low - 0.5, high + 0.5);
    }
    let n = bins as usize;
    let edge = |i: usize| if i == n { high } else { low + (high - low) * (i as f64 / n as f64) };
    let edges: Vec<f64> = (0..=n).map(edge).collect();
    let mut counts = vec![0 as INT; n];
    for value in values {
        // From the edges themselves, so a value on one is always counted to its right. The last bin
        // has both of its edges.
        counts[edges.partition_point(|e| e <= value).clamp(1, n) - 1] += 1;
    }
    let list = |values: Vec<f64>| Dynamic::from(values.into_iter().map(Dynamic::from_float).collect::<Array>());
    Ok(map([("centers", list(edges.windows(2).map(|e| e[0] + (e[1] - e[0]) / 2.0).collect())),
            ("counts", counts.into_iter().map(Dynamic::from_int).collect::<Array>().into()),
            ("edges", list(edges))]))
}

fn describe(value: &Dynamic) -> Outcome<Map> {
    let all = with_gaps(value)?.len();
    let values = sorted(numbers(value, 1, "describe")?);
    let spread = (values.len() > 1).then(|| variance(&values).sqrt());
    Ok(map([("count", (values.len() as INT).into()), ("missing", ((all - values.len()) as INT).into()), ("mean", mean(&values).into()),
            ("std", optional(spread)), ("min", values[0].into()), ("q1", quantile(&values, 0.25).into()),
            ("median", quantile(&values, 0.5).into()), ("q3", quantile(&values, 0.75).into()), ("max", values[values.len() - 1].into())]))
}

/// A line through points, by least squares.
#[derive(Clone, Debug)]
pub struct Regression {
    slope: f64,
    intercept: f64,
    r_squared: Option<f64>,
    /// Two points fit exactly, which leaves nothing to judge the slope by.
    slope_error: Option<f64>,
    p_value: Option<f64>,
}

impl std::fmt::Display for Regression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sign = if self.slope < 0.0 { "-" } else { "+" };
        write!(f, "y = {} {} {}x", format_float(self.intercept), sign, format_float(self.slope.abs()))?;
        self.r_squared.map_or(Ok(()), |r| write!(f, " (r² = {:.4})", r))
    }
}

impl Regression {
    /// The line's formula in x, without `y =`.
    pub(crate) fn latex(&self) -> String {
        let sign = if self.slope < 0.0 { "-" } else { "+" };
        format!("{} {} {}x", number_latex(self.intercept), sign, number_latex(self.slope.abs()))
    }
}

fn linear_regression(x: &[f64], y: &[f64]) -> Outcome<Regression> {
    if all_same(x) {
        return fail("`linear_regression` needs x values that vary, but they're all the same.");
    }
    let (sxx, sxy, syy) = (spread(x, x), spread(x, y), spread(y, y));
    let (mx, my) = (mean(x), mean(y));
    let slope = sxy / sxx;
    let left: f64 = x.iter().zip(y).map(|(x, y)| ((y - my) - slope * (x - mx)).powi(2)).sum();
    let df = x.len() as f64 - 2.0;
    let slope_error = (df > 0.0).then(|| (left / df / sxx).sqrt());
    Ok(Regression { slope,
                    intercept: my - slope * mx,
                    r_squared: (!all_same(y)).then(|| (1.0 - left / syy).clamp(0.0, 1.0)),
                    slope_error,
                    // Without variation in y there's no slope and no error: nothing to test.
                    p_value: slope_error.filter(|_| !all_same(y)).map(|e| two_sided(slope / e, df)) })
}

pub(crate) fn module() -> Shared<Module> {
    let mut m = Module::new();
    m.set_id("stats");
    m.set_custom_type::<Distribution>("Distribution");
    m.set_custom_type::<Regression>("Regression");
    lists(&mut m);
    tests(&mut m);
    distributions(&mut m);
    m.build_index();
    m.into()
}

fn lists(m: &mut Module) {
    macro_rules! summaries {
        ($($name:literal, $least:literal => $work:expr),+ $(,)?) => { $(
            m.set_native_fn($name, |x: Dynamic| {
                let work: fn(Vec<f64>) -> f64 = $work;
                Ok(work(numbers(&x, $least, $name)?))
            });
        )+ };
    }
    summaries!("mean", 1 => |x| mean(&x),
               "median", 1 => |x| quantile(&sorted(x), 0.5),
               "mode", 1 => |x| mode(&sorted(x)),
               "variance", 2 => |x| variance(&x),
               "std", 2 => |x| variance(&x).sqrt(),
               "sem", 2 => |x| (variance(&x) / x.len() as f64).sqrt(),
               "min", 1 => |x| x.into_iter().fold(f64::INFINITY, f64::min),
               "max", 1 => |x| x.into_iter().fold(f64::NEG_INFINITY, f64::max),
               "range", 1 => |x| { let x = sorted(x); x[x.len() - 1] - x[0] },
               "iqr", 1 => |x| { let x = sorted(x); quantile(&x, 0.75) - quantile(&x, 0.25) });
    m.set_native_fn("quantile", |x: Dynamic, p: Dynamic| {
         let p = probability(&p, "The quantile")?;
         Ok(quantile(&sorted(numbers(&x, 1, "quantile")?), p))
     });
    let varied = |x: &Dynamic, least: usize, work: &str| {
        let values = numbers(x, least, work)?;
        if all_same(&values) { fail(format!("`{}` needs values that vary, but these are all the same.", work)) } else { Ok(values) }
    };
    // Both corrected for a sample, as Excel and pandas do. A normal distribution has a kurtosis of 0.
    m.set_native_fn("skewness", move |x: Dynamic| {
         let x = varied(&x, 3, "skewness")?;
         let n = x.len() as f64;
         Ok(moment(&x, 3) * (n * (n - 1.0)).sqrt() / (n - 2.0))
     });
    m.set_native_fn("kurtosis", move |x: Dynamic| {
         let x = varied(&x, 4, "kurtosis")?;
         let n = x.len() as f64;
         Ok(((n + 1.0) * (moment(&x, 4) - 3.0) + 6.0) * (n - 1.0) / ((n - 2.0) * (n - 3.0)))
     });
    m.set_native_fn("describe", |x: Dynamic| describe(&x));

    m.set_native_fn("covariance", |x: Dynamic, y: Dynamic| {
         let (x, y) = pairs(&x, &y, 2, "covariance")?;
         Ok(spread(&x, &y) / (x.len() as f64 - 1.0))
     });
    m.set_native_fn("correlation", |x: Dynamic, y: Dynamic| {
         let (x, y) = pairs(&x, &y, 2, "correlation")?;
         correlation(&x, &y, "correlation")
     });
    m.set_native_fn("spearman", |x: Dynamic, y: Dynamic| {
         let (x, y) = pairs(&x, &y, 2, "spearman")?;
         correlation(&ranks(&x), &ranks(&y), "spearman")
     });
    m.set_native_fn("linear_regression", |x: Dynamic, y: Dynamic| {
         let (x, y) = pairs(&x, &y, 2, "linear_regression")?;
         linear_regression(&x, &y)
     });
    let getter = |name: &str| FuncRegistration::new_getter(name).with_namespace(FnNamespace::Global);
    getter("slope").set_into_module(m, |r: &mut Regression| r.slope);
    getter("intercept").set_into_module(m, |r: &mut Regression| r.intercept);
    getter("r_squared").set_into_module(m, |r: &mut Regression| optional(r.r_squared));
    getter("slope_error").set_into_module(m, |r: &mut Regression| optional(r.slope_error));
    getter("p_value").set_into_module(m, |r: &mut Regression| optional(r.p_value));
    method("predict").set_into_module(m, |r: &mut Regression, x: Dynamic| -> Outcome<Dynamic> {
                         let at = |x: f64| r.intercept + r.slope * x;
                         match number(&x) {
                             Some(x) => Ok(at(x).into()),
                             None => Ok(like(&x, with_gaps(&x)?.into_iter().map(|x| x.map(at)).collect())),
                         }
                     });
    method("latex").set_into_module(m, |r: &mut Regression| r.latex());
    method("to_string").set_into_module(m, |r: &mut Regression| r.to_string());
    method("to_debug").set_into_module(m, |r: &mut Regression| r.to_string());

    m.set_native_fn("z_scores", move |x: Dynamic| {
         let values = varied(&x, 2, "z_scores")?;
         let (middle, deviation) = (mean(&values), variance(&values).sqrt());
         Ok(like(&x, with_gaps(&x)?.into_iter().map(|v| v.map(|v| (v - middle) / deviation)).collect()))
     });
    m.set_native_fn("ranks", |x: Dynamic| {
         let gaps = with_gaps(&x)?;
         let mut ranked = ranks(&gaps.iter().flatten().copied().collect::<Vec<_>>()).into_iter();
         Ok(like(&x, gaps.iter().map(|v| v.and_then(|_| ranked.next())).collect()))
     });
    m.set_native_fn("histogram", |x: Dynamic, bins: INT| histogram(&numbers(&x, 1, "histogram")?, bins));
}

fn tests(m: &mut Module) {
    m.set_native_fn("t_test", |x: Dynamic, y: Dynamic| {
         let x = numbers(&x, 2, "t_test")?;
         match number(&y) {
             Some(expected) if expected.is_finite() => one_sample(&x, expected),
             Some(_) => fail("`t_test` needs an ordinary number to compare with."),
             None => welch(&x, &numbers(&y, 2, "t_test")?),
         }
     });
    m.set_native_fn("paired_t_test", |x: Dynamic, y: Dynamic| {
         let (x, y) = pairs(&x, &y, 2, "paired_t_test")?;
         one_sample(&x.iter().zip(&y).map(|(x, y)| x - y).collect::<Vec<_>>(), 0.0)
     });
    m.set_native_fn("anova", |groups: Array| anova(&groups));
    m.set_native_fn("chi_square", |observed: Dynamic, expected: Dynamic| chi_square(&observed, &expected));
    m.set_native_fn("confidence_interval", |x: Dynamic, level: Dynamic| {
         let level = probability(&level, "The confidence level")?;
         confidence_interval(&numbers(&x, 2, "confidence_interval")?, level)
     });
}

fn distributions(m: &mut Module) {
    let one = |name: &'static str, make: fn(f64) -> Distribution| {
        move |value: Dynamic| match number(&value) {
            Some(v) if v > 0.0 && v <= distribution::MAX_PARAMETER => Ok(make(v)),
            _ => fail(format!("`{}` needs a number above 0, up to 10,000,000, not {}.", name, value)),
        }
    };
    m.set_native_fn("student_t", one("student_t", |df| Distribution::StudentT { df }));
    m.set_native_fn("chi_squared", one("chi_squared", |df| Distribution::ChiSquared { df }));
    m.set_native_fn("poisson", one("poisson", |rate| Distribution::Poisson { rate }));
    m.set_native_fn("normal", |mean: Dynamic, std: Dynamic| match (number(&mean), number(&std)) {
         (Some(mean), Some(std)) if mean.is_finite() && std.is_finite() && std > 0.0 => Ok(Distribution::Normal { mean, std }),
         _ => fail(format!("`normal` needs a mean and a spread above 0, not {} and {}.", mean, std)),
     });
    m.set_native_fn("f", |df1: Dynamic, df2: Dynamic| {
         let allowed = |v: &f64| *v > 0.0 && *v <= distribution::MAX_PARAMETER;
         match (number(&df1).filter(allowed), number(&df2).filter(allowed)) {
             (Some(df1), Some(df2)) => Ok(Distribution::F { df1, df2 }),
             _ => fail(format!("`f` needs two numbers above 0, up to 10,000,000, not {} and {}.", df1, df2)),
         }
     });
    m.set_native_fn("binomial", |n: INT, p: Dynamic| {
         if n < 0 || n as f64 > distribution::MAX_PARAMETER {
             return fail(format!("`binomial` needs a number of tries from 0 to 10,000,000, not {}.", n));
         }
         Ok(Distribution::Binomial { n: n as f64,
                                     p: probability(&p, "The chance of success")? })
     });

    let input = |value: &Dynamic| match number(value) {
        Some(x) if !x.is_nan() => Ok(x),
        _ => fail(format!("This needs a number, not {}.", value.type_name())),
    };
    method("pdf").set_into_module(m, move |d: &mut Distribution, x: Dynamic| input(&x).map(|x| d.density(x)));
    method("cdf").set_into_module(m, move |d: &mut Distribution, x: Dynamic| input(&x).map(|x| d.lower(x)));
    method("quantile").set_into_module(m, |d: &mut Distribution, p: Dynamic| probability(&p, "The probability").map(|p| d.quantile(p)));
    let getter = |name: &str| FuncRegistration::new_getter(name).with_namespace(FnNamespace::Global);
    getter("mean").set_into_module(m, |d: &mut Distribution| optional(d.mean()));
    getter("std").set_into_module(m, |d: &mut Distribution| optional(d.std()));
    method("latex").set_into_module(m, |d: &mut Distribution| d.latex());
    method("to_string").set_into_module(m, |d: &mut Distribution| d.to_string());
    method("to_debug").set_into_module(m, |d: &mut Distribution| d.to_string());
}

/// A method, which works without the module's name.
fn method(name: &str) -> FuncRegistration {
    FuncRegistration::new(name).with_namespace(FnNamespace::Global)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = "let x = [10, 8, 13, 9, 11, 14, 6, 4, 12, 7, 5];
        let y = [8.04, 6.95, 7.58, 8.81, 8.33, 9.96, 7.24, 4.26, 10.84, 4.82, 5.68];
        let a = [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0];
        let b = [1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4];";

    fn run(code: &str) -> Result<Dynamic, String> {
        let mut engine = crate::parsers::conundrum::rhai::logic_runtime::build_engine(None);
        engine.register_static_module("stats", module());
        engine.register_static_module("table", super::super::table::module());
        engine.eval::<Dynamic>(&format!("{DATA}\n{code}")).map_err(|e| e.to_string())
    }

    fn close(code: &str, expected: f64) {
        let value = run(code).unwrap_or_else(|e| panic!("{code}: {e}"));
        let value = number(&value).unwrap_or_else(|| panic!("{code} gave {value:?}"));
        assert!((value - expected).abs() <= 1e-10 * expected.abs().max(1e-3), "{code}: {value}, not {expected}");
    }

    fn refuses(code: &str, words: &str) {
        let problem = run(code).map(|v| panic!("{code} gave {v:?}")).unwrap_err();
        assert!(problem.contains(words), "{code}: {problem}");
    }

    #[test]
    fn summaries_match_scipy() {
        close("stats::mean(a)", 0.75);
        close("stats::median(a)", 0.35);
        close("stats::variance(a)", 3.2005555555555554);
        close("stats::std(a) ** 2", 3.2005555555555554);
        close("stats::quantile(a, 0.1)", -1.24);
        close("stats::iqr(a)", 1.875);
        close("stats::range(a)", 5.3);
        close("stats::skewness(a)", 0.5809206737398492);
        close("stats::kurtosis(a)", -0.6298223703225778);
        close("stats::mode([3, 1, 3, 1, 2])", 1.0);
        close("stats::mean([1e308, 1e308])", 1e308);
        close("stats::describe([1, (), 3]).missing", 1.0);
    }

    #[test]
    fn relationships_and_tests_match_scipy() {
        close("stats::covariance(x, y)", 5.501);
        close("stats::correlation(x, y)", 0.8164205163448396);
        close("stats::spearman(x, y)", 0.8181818181818182);
        close("stats::linear_regression(x, y).slope", 0.5000909090909091);
        close("stats::linear_regression(x, y).intercept", 3.0000909090909103);
        close("stats::linear_regression(x, y).r_squared", 0.666542459508775);
        close("stats::linear_regression(x, y).p_value", 0.00216962887307879);
        close("stats::linear_regression(x, y).slope_error", 0.11790550059563408);
        close("stats::linear_regression([0, 1], [1, 3]).predict(10)", 21.0);
        close("stats::linear_regression([0, 1], [1, 3]).predict([10, ()])[0]", 21.0);
        close("stats::t_test(a, b).statistic", -1.8608134674868526);
        close("stats::t_test(a, b).p_value", 0.07939414018735823);
        close("stats::t_test(a, b).df", 17.776473516178488);
        close("stats::t_test(a, 1).p_value", 0.6689866236146749);
        close("stats::paired_t_test(a, b).statistic", -4.062127683382037);
        close("stats::paired_t_test(a, b).p_value", 0.00283289019738427);
        let groups = "[[4.17,5.58,5.18,6.11,4.5,4.61,5.17,4.53,5.33,5.14],[4.81,4.17,4.41,3.59,5.87,3.83,6.03,4.89,4.32,4.69],
            [6.31,5.12,5.54,5.5,5.37,5.29,4.92,6.15,5.8,5.26]]";
        close(&format!("stats::anova({groups}).statistic"), 4.846087862380136);
        close(&format!("stats::anova({groups}).p_value"), 0.0159099583256229);
        close("stats::chi_square([16,18,16,14,12,12], [16,16,16,16,16,8]).p_value", 0.6233876277495822);
        close("stats::confidence_interval(a, 0.95).low", -0.529780413557853);
        close("stats::confidence_interval(a, 0.95).high", 2.029780413557853);
        close("stats::normal(0, 1).cdf(0)", 0.5);
        close("stats::student_t(9).std ** 2", 9.0 / 7.0);
    }

    #[test]
    fn columns_work_and_keep_their_gaps() {
        let table = "let t = table::from_columns(#{ v: [3, (), 1, 3], w: [6, 9, 2, 6] });";
        close(&format!("{table} stats::mean(t[\"v\"])"), 7.0 / 3.0);
        close(&format!("{table} stats::correlation(t[\"v\"], t[\"w\"])"), 1.0);
        close(&format!("{table} t[\"r\"] = stats::ranks(t[\"v\"]); t[\"r\"][3]"), 2.5);
        assert!(run(&format!("{table} t[\"z\"] = stats::z_scores(t[\"v\"]); t[\"z\"][1]")).unwrap().is_unit());
    }

    #[test]
    fn histograms_count_every_value() {
        assert_eq!(run("stats::histogram(a, 5).counts").unwrap().to_string(), "[2, 3, 2, 1, 2]");
        assert_eq!(run("stats::histogram([4, 4], 3).counts").unwrap().to_string(), "[0, 2, 0]");
        close("let h = stats::histogram([0.1, 0.2, 0.3, 0.7], 7); let n = 0; for c in h.counts { n += c; } n", 4.0);
    }

    #[test]
    fn says_what_is_wrong() {
        refuses("stats::mean([])", "there are none");
        refuses("stats::std([1])", "there is 1");
        refuses("stats::mean([1, \"two\"])", "needs numbers");
        refuses("stats::mean(\"text\")", "a list of numbers or a column");
        refuses("stats::correlation([1, 2], [1, 2, 3])", "same length");
        refuses("stats::correlation([1, 1], [1, 2])", "values that vary");
        refuses("stats::t_test([2, 2, 2], 1)", "values that vary");
        refuses("stats::linear_regression([1, 1], [1, 2])", "x values that vary");
        refuses("stats::quantile([1], 2)", "from 0 to 1");
        refuses("stats::histogram([1], 0)", "1 to 1000 bins");
        refuses("stats::chi_square([1, 2], [1, 5])", "same total");
        refuses("stats::confidence_interval([1, 2], 1)", "between 0 and 1");
        refuses("stats::normal(0, 0)", "a spread above 0");
        refuses("stats::normal(0, 1).quantile(1.5)", "from 0 to 1");
        assert!(run("stats::linear_regression([0, 1], [1, 3]).p_value").unwrap().is_unit());
        close("stats::linear_regression([0, 1, 2], [1, 3, 5]).p_value", 0.0);
    }
}
