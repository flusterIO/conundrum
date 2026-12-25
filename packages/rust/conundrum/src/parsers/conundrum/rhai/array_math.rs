//! Calculating with n-dimensional arrays, with NumPy's rules: what fits together, what missing
//! values do, and which way things round.

use nalgebra::Complex;
use ndarray::{ArcArray, ArrayView, ArrayView1, Axis, IxDyn, Order, Zip};
use rhai::{Array, Dynamic, Engine, FLOAT, INT};

use super::array_functions::{Outcome, fail, from_list, number_or_array, shaped};
use crate::ecosystem::arrays::nd_array::{ComplexValues, NdArray, Values, check_size, count, shown_shape};

type C64 = Complex<f64>;

pub(super) fn register(engine: &mut Engine) {
    operators(engine);
    functions(engine);
    summaries(engine);
    engine.register_fn("real", |a: NdArray| match a.values() {
              Values::Real(_) => Ok(a.clone()),
              Values::Complex(v) => made(Values::Real(v.map(|v| v.re).into_shared())),
          });
    engine.register_fn("imag", |a: NdArray| match a.values() {
              Values::Real(v) => made(Values::Real(v.map(|_| 0.0).into_shared())),
              Values::Complex(v) => made(Values::Real(v.map(|v| v.im).into_shared())),
          });
    engine.register_fn("conj", |a: NdArray| match a.values() {
              Values::Real(_) => Ok(a.clone()),
              Values::Complex(v) => made(Values::Complex(v.map(|v| v.conj()).into_shared())),
          });
    engine.register_fn("abs", |a: NdArray| match a.values() {
              Values::Real(v) => made(Values::Real(v.map(|v| v.abs()).into_shared())),
              Values::Complex(v) => made(Values::Real(v.map(|v| v.norm()).into_shared())),
          });
}

fn made(values: Values) -> Outcome<NdArray> {
    NdArray::new(values).or_else(fail)
}

fn to_complex(values: &Values) -> ComplexValues {
    match values {
        Values::Real(v) => v.map(|v| C64::from(*v)).into_shared(),
        Values::Complex(v) => v.clone(),
    }
}

/// The shape two arrays have together. A side of 1, or a missing one, stretches to fit the other.
fn broadcast_shape(a: &[usize], b: &[usize]) -> Option<Vec<usize>> {
    let sides = a.len().max(b.len());
    let side = |shape: &[usize], i: usize| (i + shape.len()).checked_sub(sides).map_or(1, |i| shape[i]);
    (0..sides).map(|i| match (side(a, i), side(b, i)) {
                  (x, y) if x == y => Some(x),
                  (1, y) => Some(y),
                  (x, 1) => Some(x),
                  _ => None,
              })
              .collect()
}

/// `f` of every pair of values, once the smaller array is stretched to fit. The result's size is
/// checked before anything is allocated.
fn zip(a: &NdArray, b: &NdArray, real: impl Fn(f64, f64) -> f64, complex: Option<fn(C64, C64) -> C64>) -> Outcome<NdArray> {
    let Some(shape) = broadcast_shape(a.shape(), b.shape()) else {
        return fail(format!("A {a} and a {b} don't fit together. Each side has to match, or be 1."));
    };
    check_size(&shape).or_else(fail)?;
    fn pairs<T: Copy>(a: ArrayView<T, IxDyn>, b: ArrayView<T, IxDyn>, shape: &[usize], f: impl Fn(T, T) -> T) -> Outcome<ArcArray<T, IxDyn>> {
        match (a.broadcast(shape), b.broadcast(shape)) {
            (Some(a), Some(b)) => Ok(Zip::from(a).and(b).map_collect(|x, y| f(*x, *y)).into_shared()),
            _ => fail("These arrays don't fit together."),
        }
    }
    made(match (a.values(), b.values()) {
             (Values::Real(a), Values::Real(b)) => Values::Real(pairs(a.view(), b.view(), &shape, real)?),
             (x, y) => match complex {
                 Some(f) => Values::Complex(pairs(to_complex(x).view(), to_complex(y).view(), &shape, f)?),
                 None => return a.real().and(b.real()).map_or_else(fail, |_| fail("This works on ordinary numbers only.")),
             },
         })
}

/// A number as an array without dimensions, which fits with any other.
fn single(value: f64) -> Outcome<NdArray> {
    made(Values::Real(shaped(&[], vec![value])?))
}

/// What's left after dividing, with the sign of the divisor, as in NumPy and Python.
fn remainder(a: f64, b: f64) -> f64 {
    let left = a % b;
    if left != 0.0 && (left < 0.0) != (b < 0.0) { left + b } else { left }
}

fn power(base: C64, exponent: C64) -> C64 {
    if exponent.im == 0.0 && exponent.re.fract() == 0.0 && exponent.re.abs() < 100.0 { base.powi(exponent.re as i32) } else { base.powc(exponent) }
}

fn operators(engine: &mut Engine) {
    macro_rules! binary {
        ($op:literal, $real:expr, $complex:expr) => {
            engine.register_fn($op, |a: NdArray, b: NdArray| zip(&a, &b, $real, $complex));
            engine.register_fn($op, |a: NdArray, b: FLOAT| zip(&a, &single(b)?, $real, $complex));
            engine.register_fn($op, |a: FLOAT, b: NdArray| zip(&single(a)?, &b, $real, $complex));
            engine.register_fn($op, |a: NdArray, b: INT| zip(&a, &single(b as f64)?, $real, $complex));
            engine.register_fn($op, |a: INT, b: NdArray| zip(&single(a as f64)?, &b, $real, $complex));
            engine.register_fn($op, |a: NdArray, b: Array| zip(&a, &from_list(&b)?, $real, $complex));
            engine.register_fn($op, |a: Array, b: NdArray| zip(&from_list(&a)?, &b, $real, $complex));
        };
    }
    binary!("+", |a, b| a + b, Some(|a, b| a + b));
    binary!("-", |a, b| a - b, Some(|a, b| a - b));
    binary!("*", |a, b| a * b, Some(|a, b| a * b));
    binary!("/", |a, b| a / b, Some(|a, b| a / b));
    binary!("%", remainder, None);
    binary!("**", f64::powf, Some(power));
    binary!("atan2", f64::atan2, None);
    engine.register_fn("-", |a: NdArray| map(&a, |v| -v, Some(|v| -v)));
    fn same(a: &NdArray, b: &NdArray) -> bool {
        a.shape() == b.shape() && match (a.values(), b.values()) {
            (Values::Real(a), Values::Real(b)) => a == b,
            (a, b) => to_complex(a) == to_complex(b),
        }
    }
    engine.register_fn("==", |a: NdArray, b: NdArray| same(&a, &b));
    engine.register_fn("!=", |a: NdArray, b: NdArray| !same(&a, &b));
}

/// `f` of every value.
fn map(a: &NdArray, real: impl Fn(f64) -> f64, complex: Option<fn(C64) -> C64>) -> Outcome<NdArray> {
    made(match (a.values(), complex) {
             (Values::Complex(v), Some(f)) => Values::Complex(v.map(|v| f(*v)).into_shared()),
             _ => Values::Real(a.real().or_else(fail)?.map(|v| real(*v)).into_shared()),
         })
}

/// The number with its imaginary part on the same side as `side`.
fn with_sign(value: C64, side: f64) -> C64 {
    C64::new(value.re, value.im.copysign(side))
}

fn functions(engine: &mut Engine) {
    macro_rules! unary {
        ($($name:literal => $real:expr, $complex:expr;)*) => {
            $(engine.register_fn($name, |a: NdArray| map(&a, $real, $complex));)*
        };
    }
    unary! {
        "sin" => f64::sin, Some(|v| v.sin());
        "cos" => f64::cos, Some(|v| v.cos());
        "tan" => f64::tan, Some(|v| v.tan());
        // On the real axis past 1, the side NumPy takes.
        "asin" => f64::asin, Some(|v| with_sign(v.asin(), v.im));
        "acos" => f64::acos, Some(|v| with_sign(v.acos(), -v.im));
        "atan" => f64::atan, Some(|v| v.atan());
        "sinh" => f64::sinh, Some(|v| v.sinh());
        "cosh" => f64::cosh, Some(|v| v.cosh());
        "tanh" => f64::tanh, Some(|v| v.tanh());
        "exp" => f64::exp, Some(|v| v.exp());
        "ln" => f64::ln, Some(|v| v.ln());
        "log" => f64::log10, Some(|v| v.ln() / std::f64::consts::LN_10);
        "sqrt" => f64::sqrt, Some(|v| v.sqrt());
        "floor" => f64::floor, None;
        "ceiling" => f64::ceil, None;
        // Halves go to the even number, as in NumPy.
        "round" => f64::round_ties_even, None;
        "sign" => |v: f64| if v == 0.0 { 0.0 } else { v.signum() }, None;
    }
    engine.register_fn("round", |a: NdArray, places: INT| {
              let scale = 10f64.powi(places.unsigned_abs().min(300) as i32);
              map(&a,
                  |v| {
                      let rounded = if places < 0 { (v / scale).round_ties_even() * scale } else { (v * scale).round_ties_even() / scale };
                      // Too large to have digits there.
                      if rounded.is_finite() { rounded } else { v }
                  },
                  None)
          });
}

/// Adds up in blocks, so rounding doesn't build up over millions of values.
fn total<T: Copy + std::iter::Sum<T>>(values: ArrayView1<T>) -> T {
    values.axis_chunks_iter(Axis(0), 1024).map(|block| block.iter().copied().sum::<T>()).sum()
}

fn mean(values: ArrayView1<f64>) -> f64 {
    total(values) / values.len() as f64
}

/// The largest or smallest value. A missing one spreads, as in NumPy.
fn extreme(values: ArrayView1<f64>, pick: fn(f64, f64) -> f64) -> f64 {
    values.iter().copied().reduce(|a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { pick(a, b) }).unwrap_or(f64::NAN)
}

fn spread(values: ArrayView1<f64>) -> f64 {
    let mean = mean(values);
    (total(values.map(|v| (v - mean).powi(2)).view()) / values.len() as f64).sqrt()
}

/// The axis someone means: from 0, or from the end when negative.
pub(super) fn axis_of(a: &NdArray, axis: INT) -> Outcome<usize> {
    let sides = a.shape().len();
    let at = if axis < 0 { axis + sides as INT } else { axis };
    match usize::try_from(at) {
        Ok(at) if at < sides => Ok(at),
        _ if sides == 0 => fail("This array has no dimensions, so it has no axes."),
        _ => fail(format!("There's no axis {axis} in a {a}. They're 0 to {}.", sides - 1)),
    }
}

/// `real` or `complex` of every value, or of each line of them along `axis`.
fn summarize(a: &NdArray, axis: Option<INT>, real: impl Fn(ArrayView1<f64>) -> f64, complex: impl Fn(ArrayView1<C64>) -> C64) -> Outcome<Dynamic> {
    fn along<T: Clone>(values: &ArcArray<T, IxDyn>, axis: Option<usize>, f: impl Fn(ArrayView1<T>) -> T) -> Outcome<ArcArray<T, IxDyn>> {
        match axis {
            Some(axis) => Ok(values.map_axis(Axis(axis), f).into_shared()),
            None => {
                let line = values.to_shape((values.len(), Order::RowMajor)).or_else(|e| fail(e.to_string()))?;
                shaped(&[], vec![f(line.view())])
            }
        }
    }
    let axis = axis.map(|axis| axis_of(a, axis)).transpose()?;
    Ok(number_or_array(made(match a.values() {
                                Values::Real(v) => Values::Real(along(v, axis, real)?),
                                Values::Complex(v) => Values::Complex(along(v, axis, complex)?),
                            })?))
}

fn extremes(a: &NdArray, axis: Option<INT>, pick: fn(f64, f64) -> f64) -> Outcome<Dynamic> {
    if a.real().is_err() {
        return fail("Complex numbers have no order, so there's no largest or smallest. Use `.abs()` to compare their sizes.");
    }
    let length = match axis {
        Some(axis) => a.shape()[axis_of(a, axis)?],
        None => a.len(),
    };
    if length == 0 {
        return fail(format!("This array is empty ({}), so it has no largest or smallest value.", shown_shape(a.shape())));
    }
    summarize(a, axis, |v| extreme(v, pick), |v| v[0])
}

/// How far complex numbers are from their mean, which is an ordinary number.
fn sizes_from_mean(a: &NdArray, axis: Option<INT>) -> Outcome<Dynamic> {
    summarize(a, axis, spread, |v| {
        let mean = total(v) / v.len() as f64;
        (total(v.map(|v| (v - mean).norm_sqr()).view()) / v.len() as f64).sqrt().into()
    }).and_then(|value| match (value.read_lock::<NdArray>().map(|v| v.clone()), a.values()) {
          (Some(array), Values::Complex(_)) => made(Values::Real(to_complex(array.values()).map(|v| v.re).into_shared())).map(Dynamic::from),
          (None, Values::Complex(_)) => Ok(value.read_lock::<rhai::Map>().and_then(|map| map.get("re").cloned()).unwrap_or(Dynamic::UNIT)),
          _ => Ok(value),
      })
}

fn summaries(engine: &mut Engine) {
    macro_rules! summary {
        ($($name:literal => $f:expr;)*) => { $(
            engine.register_fn($name, |a: NdArray| -> Outcome<Dynamic> { $f(&a, None) });
            engine.register_fn($name, |a: NdArray, axis: INT| -> Outcome<Dynamic> { $f(&a, Some(axis)) });
        )* };
    }
    summary! {
        "sum" => |a, axis| summarize(a, axis, total, total);
        "mean" => |a, axis| summarize(a, axis, mean, |v| total(v) / v.len() as f64);
        "min" => |a, axis| extremes(a, axis, f64::min);
        "max" => |a, axis| extremes(a, axis, f64::max);
        "std" => sizes_from_mean;
    }
    engine.register_fn("cumsum", |a: NdArray| {
              if a.shape().len() != 1 {
                  return fail(format!("`cumsum` needs one dimension, and this is a {a}. Pick a row or column, or add `.flatten()` first."));
              }
              fn running<T: Copy + std::ops::Add<Output = T>>(values: impl Iterator<Item = T>, zero: T) -> Vec<T> {
                  values.scan(zero, |total, v| {
                            *total = *total + v;
                            Some(*total)
                        })
                        .collect()
              }
              made(match a.values() {
                       Values::Real(v) => Values::Real(shaped(a.shape(), running(v.iter().copied(), 0.0))?),
                       Values::Complex(v) => Values::Complex(shaped(a.shape(), running(v.iter().copied(), C64::from(0.0)))?),
                   })
          });
}

/// The same values, read row by row, in another shape. One side can be -1, for whatever fits.
pub(super) fn reshape(a: &NdArray, sides: &Array) -> Outcome<NdArray> {
    let Some(mut sides) = sides.iter().map(|side| side.as_int().ok().filter(|side| *side >= -1)).collect::<Option<Vec<INT>>>() else {
        return fail("A shape is a list of whole numbers, like `a.reshape([20, 50])`.");
    };
    let shown = || sides_text(&sides);
    let problem = |holds: String| format!("{} values don't fit in a shape of {}, which holds {}.", a.len(), shown(), holds);
    let known = |sides: &[INT]| count(&sides.iter().filter(|side| **side >= 0).map(|side| *side as usize).collect::<Vec<_>>());
    let held = known(&sides);
    match sides.iter().filter(|side| **side == -1).count() {
        0 if held == Some(a.len()) => {}
        0 => return fail(problem(held.map_or("far more".to_string(), |held| held.to_string()))),
        1 => match held {
            Some(held) if held > 0 && a.len() % held == 0 => {
                let missing = (a.len() / held) as INT;
                sides.iter_mut().filter(|side| **side == -1).for_each(|side| *side = missing);
            }
            Some(held) => return fail(problem(format!("a multiple of {held}"))),
            None => return fail(problem("far more".to_string())),
        },
        _ => return fail("Only one side of a shape can be -1."),
    }
    let shape: Vec<usize> = sides.iter().map(|side| *side as usize).collect();
    in_shape(a, &shape)
}

fn sides_text(sides: &[INT]) -> String {
    if sides.is_empty() { "no sides".to_string() } else { sides.iter().map(INT::to_string).collect::<Vec<_>>().join("×") }
}

/// Shares the array's memory when its values are already in order.
pub(super) fn in_shape(a: &NdArray, shape: &[usize]) -> Outcome<NdArray> {
    /// The values in their new shape, and whether they're shared.
    fn change<T: Clone>(v: &ArcArray<T, IxDyn>, shape: &[usize]) -> Outcome<(ArcArray<T, IxDyn>, bool)> {
        let shares = v.is_standard_layout();
        let ordered = if shares { v.clone() } else { v.as_standard_layout().into_owned().into_shared() };
        ordered.into_shape_with_order(IxDyn(shape)).map(|v| (v, shares)).or_else(|e| fail(e.to_string()))
    }
    let (values, shares) = match a.values() {
        Values::Real(v) => change(v, shape).map(|(v, shares)| (Values::Real(v), shares))?,
        Values::Complex(v) => change(v, shape).map(|(v, shares)| (Values::Complex(v), shares))?,
    };
    if shares { Ok(a.sharing(values)) } else { made(values) }
}
