//! `array(…)`: the n-dimensional arrays of the host's library, and ones made from lists.

use std::ops::{Range, RangeInclusive};

use nalgebra::Complex;
use ndarray::{Array as Grid, ArcArray, Axis, IxDyn, Slice};
use rhai::{Array, Dynamic, Engine, EvalAltResult, FuncRegistration, INT, Map, NativeCallContext};

use super::array_math::{self, axis_of, in_shape, reshape};
use crate::{
    ecosystem::{
        arrays::nd_array::{NdArray, Values},
        modules::{builtin::linear_algebra::Matrix, module_session::array_in},
    },
    parsers::conundrum::rhai::rhai_value_format::{format_dynamic, format_float},
};

pub(super) type Outcome<T> = Result<T, Box<EvalAltResult>>;

pub(super) fn fail<T>(message: impl Into<String>) -> Outcome<T> {
    Err(message.into().into())
}

/// Runs the same code on either kind of values, and wraps the array it gives.
macro_rules! either {
    ($values:expr, $v:ident => $result:expr) => {
        match $values {
            Values::Real($v) => Values::Real($result),
            Values::Complex($v) => Values::Complex($result),
        }
    };
}

pub(super) fn register(engine: &mut Engine) {
    engine.register_type_with_name::<NdArray>("NDArray");
    // `true`: what it gives can change, so it's never worked out while compiling.
    FuncRegistration::new("array").with_volatility(true)
                                  .register_into_engine(engine, |context: NativeCallContext, name: &str| array_in(&context, name).or_else(fail));
    engine.register_fn("array", |list: Array| from_list(&list));
    engine.register_get("shape", |a: &mut NdArray| -> Array { a.shape().iter().map(|side| Dynamic::from_int(*side as INT)).collect() });
    engine.register_get("ndim", |a: &mut NdArray| a.shape().len() as INT);
    engine.register_get("size", |a: &mut NdArray| a.len() as INT);
    conversions(engine);
    picking(engine);
    array_math::register(engine);
    engine.register_fn("to_string", |a: &mut NdArray| a.to_string());
    engine.register_fn("to_debug", |a: &mut NdArray| a.to_string());
}

fn conversions(engine: &mut Engine) {
    engine.register_fn("array", |a: NdArray| a);
    // A vector is a matrix with one column, and a list of numbers here.
    engine.register_fn("array", |m: Matrix| {
              let shape = if m.0.ncols() == 1 { vec![m.0.nrows()] } else { vec![m.0.nrows(), m.0.ncols()] };
              let values = m.0.row_iter().flat_map(|row| row.iter().copied().collect::<Vec<_>>()).collect();
              NdArray::new(Values::Real(shaped(&shape, values)?)).or_else(fail)
          });
    #[cfg(not(target_arch = "wasm32"))]
    engine.register_fn("array", |column: crate::ecosystem::modules::builtin::table::TableColumn| {
              let values: Vec<f64> = column.numbers().or_else(fail)?.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect();
              NdArray::new(Values::Real(shaped(&[values.len()], values)?)).or_else(fail)
          });
    engine.register_fn("to_list", |a: NdArray| to_list(&a));
}

/// Taking parts of an array. All of them share its memory.
fn picking(engine: &mut Engine) {
    engine.register_indexer_get(|a: &mut NdArray, index: INT| item(a, 0, index));
    engine.register_indexer_get(|a: &mut NdArray, range: Range<INT>| part(a, 0, range.start, range.end));
    engine.register_indexer_get(|a: &mut NdArray, range: RangeInclusive<INT>| {
              // Up to and including -1 is everything.
              let end = if *range.end() == -1 { INT::MAX } else { range.end().saturating_add(1) };
              part(a, 0, *range.start(), end)
          });
    engine.register_indexer_set(|_: &mut NdArray, _: INT, _: Dynamic| -> Outcome<()> {
              fail("An array's values can't be changed one at a time. Use a list for that, or calculate a new array from this one.")
          });
    engine.register_fn("take", |a: NdArray, axis: INT, index: INT| item(&a, axis_of(&a, axis)?, index));
    engine.register_fn("slice", |a: NdArray, axis: INT, start: INT, end: INT| part(&a, axis_of(&a, axis)?, start, end));
    engine.register_fn("row", |a: NdArray, index: INT| item(grid(&a, "row")?, 0, index));
    engine.register_fn("column", |a: NdArray, index: INT| item(grid(&a, "column")?, 1, index));
    engine.register_fn("reshape", |a: NdArray, sides: Array| reshape(&a, &sides));
    engine.register_fn("flatten", |a: NdArray| in_shape(&a, &[a.len()]));
    engine.register_fn("transpose", |a: NdArray| a.sharing(either!(a.values(), v => v.clone().reversed_axes())));
}

fn grid<'a>(a: &'a NdArray, work: &str) -> Outcome<&'a NdArray> {
    match a.shape().len() {
        2 => Ok(a),
        _ => fail(format!("`{work}` needs 2 dimensions, and this is a {a}.")),
    }
}

/// Part of an axis, up to but not including `end`. As in NumPy, ends past the edge stop there.
fn part(a: &NdArray, axis: usize, start: INT, end: INT) -> Outcome<NdArray> {
    let Some(length) = a.shape().get(axis).map(|length| *length as INT) else {
        return fail(format!("This is a {a}, so it has no axis {axis}."));
    };
    let place = |at: INT| if at < 0 { (at + length).max(0) } else { at.min(length) } as isize;
    let (start, end) = (place(start), place(end));
    let slice = Slice::new(start, Some(end.max(start)), 1);
    Ok(a.sharing(either!(a.values(), v => {
                     let mut part = v.clone();
                     part.slice_axis_inplace(Axis(axis), slice);
                     part
                 })))
}

/// Ordinary nested lists.
fn to_list(a: &NdArray) -> Outcome<Dynamic> {
    /// Rhai's limit, which counts the lists inside a list too.
    const MOST: usize = 100_000;
    let items = a.shape().iter().scan(1usize, |items, side| {
                                    *items = items.saturating_mul(*side);
                                    Some(*items)
                                });
    if items.fold(0usize, |all, items| all.saturating_add(items)) > MOST {
        return fail(format!("This is a {a}, and lists can have 100,000 items. Take a part of it first, like `a[0..10]`."));
    }
    fn nested(shape: &[usize], values: &mut impl Iterator<Item = Dynamic>) -> Dynamic {
        match shape {
            [] => values.next().unwrap_or(Dynamic::UNIT),
            [side, rest @ ..] => (0..*side).map(|_| nested(rest, values)).collect::<Array>().into(),
        }
    }
    Ok(match a.values() {
           Values::Real(v) => nested(a.shape(), &mut v.iter().map(|v| Dynamic::from_float(*v))),
           Values::Complex(v) => nested(a.shape(), &mut v.iter().map(|v| complex(*v))),
       })
}

/// A complex number, as `eigen` gives them.
pub(super) fn complex(value: Complex<f64>) -> Dynamic {
    Map::from([("re".into(), Dynamic::from_float(value.re)), ("im".into(), Dynamic::from_float(value.im))]).into()
}

/// An array as code sees it: one with no dimensions left is a number.
pub(super) fn number_or_array(array: NdArray) -> Dynamic {
    if !array.shape().is_empty() {
        return Dynamic::from(array);
    }
    match array.values() {
        Values::Real(v) => v.first().map_or(Dynamic::UNIT, |v| Dynamic::from_float(*v)),
        Values::Complex(v) => v.first().map_or(Dynamic::UNIT, |v| complex(*v)),
    }
}

/// Where `index` is on an axis with `length` items. Negative ones count from the end.
fn place(index: INT, length: usize, axis: usize) -> Outcome<usize> {
    let at = if index < 0 { index + length as INT } else { index };
    match usize::try_from(at) {
        Ok(at) if at < length => Ok(at),
        _ if length == 0 => fail(format!("There's no item {index}: axis {axis} is empty.")),
        _ => fail(format!("There's no item {index} on axis {axis}. They're 0 to {}.", length - 1)),
    }
}

/// One item along an axis, sharing the array's memory.
pub(super) fn item(array: &NdArray, axis: usize, index: INT) -> Outcome<Dynamic> {
    let Some(length) = array.shape().get(axis) else {
        return fail(format!("This is a {array}, so it has no axis {axis}."));
    };
    let at = place(index, *length, axis)?;
    Ok(number_or_array(array.sharing(either!(array.values(), v => v.clone().index_axis_move(Axis(axis), at)))))
}

/// The numbers in nested lists, and how the lists are nested.
struct Reader {
    /// The lengths found on the way to the first number.
    shape: Vec<usize>,
    /// The depth numbers are at, once one, or an empty list, is found.
    depth: Option<usize>,
    values: Vec<Complex<f64>>,
    is_complex: bool,
}

impl Reader {
    fn read(&mut self, list: &Array, depth: usize) -> Outcome<()> {
        match self.shape.get(depth) {
            Some(length) if *length != list.len() => {
                return fail(format!("These lists have different lengths, {} and {}. Lists side by side in an array need the same length.", length, list.len()));
            }
            Some(_) => {}
            None if self.depth.is_some() => return fail("An array can't mix numbers and lists at the same level."),
            None => self.shape.push(list.len()),
        }
        for value in list {
            if let Some(inner) = value.read_lock::<Array>() {
                self.read(&inner, depth + 1)?;
                continue;
            }
            let number = self.number(value)?;
            if *self.depth.get_or_insert(depth) != depth || self.shape.len() != depth + 1 {
                return fail("An array can't mix numbers and lists at the same level.");
            }
            self.values.push(number);
        }
        Ok(())
    }

    fn number(&mut self, value: &Dynamic) -> Outcome<Complex<f64>> {
        if let Ok(value) = value.as_float() {
            return Ok(value.into());
        }
        if let Ok(value) = value.as_int() {
            return Ok((value as f64).into());
        }
        if let Ok(value) = value.as_bool() {
            return Ok(f64::from(u8::from(value)).into());
        }
        let part = |map: &Map, name: &str| map.get(name).and_then(|v| v.as_float().or_else(|_| v.as_int().map(|i| i as f64)).ok());
        if let Some(map) = value.read_lock::<Map>() {
            if let (2, Some(re), Some(im)) = (map.len(), part(&map, "re"), part(&map, "im")) {
                self.is_complex = true;
                return Ok(Complex::new(re, im));
            }
        }
        fail(format!("Arrays hold numbers, not {}.", format_dynamic(value).map_or("nothing".to_string(), |v| format!("`{v}`"))))
    }
}

pub(super) fn from_list(list: &Array) -> Outcome<NdArray> {
    let mut reader = Reader { shape: Vec::new(),
                              depth: None,
                              values: Vec::new(),
                              is_complex: false };
    reader.read(list, 0)?;
    let Reader { shape, values, is_complex, .. } = reader;
    let values = if is_complex {
        shaped(&shape, values).map(Values::Complex)
    } else {
        shaped(&shape, values.into_iter().map(|v| v.re).collect()).map(Values::Real)
    }?;
    NdArray::new(values).or_else(fail)
}

pub(super) fn shaped<T: Clone>(shape: &[usize], values: Vec<T>) -> Outcome<ArcArray<T, IxDyn>> {
    Grid::from_shape_vec(IxDyn(shape), values).map(Grid::into_shared).or_else(|e| fail(e.to_string()))
}

/// The most rows and columns shown of an array.
const SHOWN: usize = 8;

/// The shape and a corner of an array, for a block that ends in one.
pub(super) fn shown(array: &NdArray) -> String {
    if array.is_empty() {
        return array.to_string();
    }
    let mut corner = array.clone();
    while corner.shape().len() > 2 {
        corner = corner.sharing(either!(corner.values(), v => v.clone().index_axis_move(Axis(0), 0)));
    }
    let numbers: Vec<Vec<String>> = {
        let columns = corner.shape().last().copied().unwrap_or(1).min(SHOWN);
        let rows = if corner.shape().len() == 2 { corner.shape()[0].min(SHOWN) } else { 1 };
        let at = |row: usize, column: usize| -> Vec<usize> { [row, column][2 - corner.shape().len()..].to_vec() };
        (0..rows).map(|row| {
                     (0..columns).map(|column| match corner.values() {
                                     Values::Real(v) => format_float(v[IxDyn(&at(row, column))]),
                                     Values::Complex(v) => {
                                         let value = v[IxDyn(&at(row, column))];
                                         let sign = if value.im < 0.0 { '-' } else { '+' };
                                         format!("{} {} {}i", format_float(value.re), sign, format_float(value.im.abs()))
                                     }
                                 })
                                 .collect()
                 })
                 .collect()
    };
    let more = |length: usize| if length > SHOWN { ", …" } else { "" };
    let rows: Vec<String> = numbers.iter()
                                   .map(|row| format!("[{}{}]", row.join(", "), more(corner.shape().last().copied().unwrap_or(1))))
                                   .collect();
    let grid = match corner.shape() {
        [] => numbers[0][0].clone(),
        [_] => rows[0].clone(),
        sides => format!("[{}{}]", rows.join(",\n "), if sides[0] > SHOWN { ",\n …" } else { "" }),
    };
    let starting = if array.shape().len() > 2 { ", starting with" } else { "" };
    format!("{array}{starting}\n{grid}")
}
