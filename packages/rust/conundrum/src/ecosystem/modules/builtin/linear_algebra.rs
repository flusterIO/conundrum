//! `import "linear_algebra" as la;`: matrices and vectors in `<Logic>` blocks, on nalgebra. Works in
//! the browser build too.
//!
//! A vector is a matrix with one column.

use nalgebra::{DMatrix, linalg::{Cholesky, SVD, SymmetricEigen}};
use rhai::{Array, Dynamic, EvalAltResult, FLOAT, FnNamespace, FuncRegistration, INT, Map, Module, Position, Shared};

use crate::{ecosystem::arrays::nd_array::NdArray, parsers::conundrum::rhai::rhai_value_format::format_float};

type Outcome<T> = Result<T, Box<EvalAltResult>>;

/// The most entries a matrix may have.
const MAX_ENTRIES: usize = 1_000_000;
/// The largest side a matrix may have for work that takes its cube in time. Rhai's limit on
/// operations doesn't cover what happens in here.
const MAX_FACTORED_SIDE: usize = 500;
/// How close two results count as equal, relative to their size: rounding, not a difference.
const ROUNDING: f64 = 1e-10;

#[derive(Clone, Debug)]
pub struct Matrix(pub(crate) DMatrix<f64>);

fn fail<T>(message: impl Into<String>) -> Outcome<T> {
    Err(Box::new(EvalAltResult::ErrorRuntime(Dynamic::from(message.into()), Position::NONE)))
}

fn number(value: &Dynamic) -> Option<f64> {
    value.as_float().ok().or_else(|| value.as_int().ok().map(|i| i as f64))
}

fn shape(m: &DMatrix<f64>) -> String {
    format!("{}×{}", m.nrows(), m.ncols())
}

/// The size of a new matrix, if it isn't too large.
fn size(rows: INT, columns: INT) -> Outcome<(usize, usize)> {
    match (usize::try_from(rows), usize::try_from(columns)) {
        (Ok(r), Ok(c)) if r > 0 && c > 0 && r.saturating_mul(c) <= MAX_ENTRIES => Ok((r, c)),
        (Ok(r), Ok(c)) if r > 0 && c > 0 => fail(format!("A {}×{} matrix is too large. It can have 1,000,000 entries.", r, c)),
        _ => fail(format!("A matrix needs at least one row and column, not {}×{}.", rows, columns)),
    }
}

/// Values from a list, or from a table's column.
fn numbers(value: &Dynamic) -> Outcome<Vec<f64>> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(column) = value.read_lock::<super::table::TableColumn>() {
        return column.complete_numbers().or_else(fail);
    }
    if let Some(array) = value.read_lock::<NdArray>() {
        return array.list().or_else(fail);
    }
    let Some(list) = value.read_lock::<Array>() else {
        return fail(format!("This needs a list of numbers, not {}.", value.type_name()));
    };
    list.iter()
        .map(|v| number(v).map_or_else(|| fail(format!("This needs numbers, but the list has {}.", if v.is_unit() { "a missing value" } else { v.type_name() })), Ok))
        .collect()
}

fn vector(value: &Dynamic) -> Outcome<Matrix> {
    if let Some(matrix) = value.read_lock::<Matrix>() {
        return Ok(matrix.clone());
    }
    let values = numbers(value)?;
    size(values.len() as INT, 1)?;
    Ok(Matrix(DMatrix::from_vec(values.len(), 1, values)))
}

fn matrix(rows: &Array) -> Outcome<Matrix> {
    let rows = rows.iter().map(numbers).collect::<Outcome<Vec<_>>>()?;
    let width = rows.first().map_or(0, Vec::len);
    size(rows.len() as INT, width as INT)?;
    if let Some(odd) = rows.iter().position(|row| row.len() != width) {
        return fail(format!("Every row needs the same length: row 0 has {} and row {} has {}.", width, odd, rows[odd].len()));
    }
    Ok(Matrix(DMatrix::from_row_iterator(rows.len(), width, rows.into_iter().flatten())))
}

fn square(m: &Matrix, work: &str) -> Outcome<()> {
    if m.0.nrows() == m.0.ncols() { Ok(()) } else { fail(format!("`{}` needs a square matrix, and this one is {}.", work, shape(&m.0))) }
}

/// Refuses a matrix too large to factor in reasonable time, or with values that would never settle.
fn factorable(m: &Matrix, work: &str) -> Outcome<()> {
    if m.0.nrows().max(m.0.ncols()) > MAX_FACTORED_SIDE {
        return fail(format!("`{}` works up to {} rows and columns, and this matrix is {}.", work, MAX_FACTORED_SIDE, shape(&m.0)));
    }
    if m.0.iter().any(|v| !v.is_finite()) {
        return fail(format!("`{}` needs ordinary numbers, but this matrix has an infinite or missing one.", work));
    }
    Ok(())
}

/// Singular values, largest first, with the vectors in the same order.
fn svd(m: &DMatrix<f64>) -> Outcome<(DMatrix<f64>, Vec<f64>, DMatrix<f64>)> {
    let Some(SVD { u: Some(u), v_t: Some(v_t), singular_values }) = m.clone().try_svd(true, true, f64::EPSILON, 10_000) else {
        return fail("The singular values couldn't be worked out.");
    };
    let mut order: Vec<usize> = (0..singular_values.len()).collect();
    order.sort_by(|a, b| singular_values[*b].total_cmp(&singular_values[*a]));
    Ok((u.select_columns(&order), order.iter().map(|i| singular_values[*i]).collect(), v_t.select_rows(&order)))
}

/// How many singular values aren't rounding away from zero.
fn rank_from(values: &[f64], m: &DMatrix<f64>) -> usize {
    let smallest = values.first().copied().unwrap_or(0.0) * f64::EPSILON * m.nrows().max(m.ncols()) as f64;
    values.iter().filter(|v| **v > smallest).count()
}

fn rank(m: &Matrix) -> Outcome<usize> {
    factorable(m, "rank")?;
    Ok(rank_from(&svd(&m.0)?.1, &m.0))
}

fn invertible(m: &Matrix, work: &str) -> Outcome<()> {
    square(m, work)?;
    let rank = rank(m)?;
    if rank < m.0.nrows() {
        return fail(format!("This {} matrix has no inverse: its rows aren't independent (its rank is {}).", shape(&m.0), rank));
    }
    Ok(())
}

fn inverse(m: &Matrix) -> Outcome<Matrix> {
    invertible(m, "inverse")?;
    m.0.clone().try_inverse().map_or_else(|| fail("This matrix has no inverse."), |i| Ok(Matrix(i)))
}

fn solve(a: &Matrix, b: &Dynamic) -> Outcome<Matrix> {
    let b = vector(b)?;
    if a.0.nrows() != b.0.nrows() {
        return fail(format!("`solve` needs as many values as equations: the matrix is {} and the right side is {}.", shape(&a.0), shape(&b.0)));
    }
    if a.0.nrows() != a.0.ncols() {
        return fail(format!("`solve` needs a square matrix, and this one is {}. For the closest fit, use `least_squares`.", shape(&a.0)));
    }
    invertible(a, "solve")?;
    a.0.clone().lu().solve(&b.0).map_or_else(|| fail("These equations don't have one solution."), |x| Ok(Matrix(x)))
}

/// The closest fit. When several are equally close, the smallest.
fn least_squares(a: &Matrix, b: &Dynamic) -> Outcome<Matrix> {
    let b = vector(b)?;
    factorable(&Matrix(DMatrix::zeros(a.0.ncols(), 1)), "least_squares")?;
    if a.0.nrows() != b.0.nrows() {
        return fail(format!("`least_squares` needs as many values as equations: the matrix is {} and the right side is {}.", shape(&a.0), shape(&b.0)));
    }
    if a.0.iter().chain(b.0.iter()).any(|v| !v.is_finite()) {
        return fail("`least_squares` needs ordinary numbers, but there's an infinite or missing one.");
    }
    let (u, values, v_t) = svd(&a.0)?;
    let kept = rank_from(&values, &a.0);
    let mut scaled = u.transpose() * &b.0;
    for (row, value) in values.iter().enumerate() {
        let factor = if row < kept { 1.0 / value } else { 0.0 };
        scaled.row_mut(row).scale_mut(factor);
    }
    Ok(Matrix(v_t.transpose() * scaled))
}

fn power(m: &Matrix, n: INT) -> Outcome<Matrix> {
    square(m, "**")?;
    factorable(m, "**")?;
    let mut base = if n < 0 { inverse(m)?.0 } else { m.0.clone() };
    let mut result = DMatrix::identity(m.0.nrows(), m.0.ncols());
    let mut left = n.unsigned_abs();
    while left > 0 {
        if left & 1 == 1 {
            result = &result * &base;
        }
        left >>= 1;
        if left > 0 {
            base = &base * &base;
        }
    }
    Ok(Matrix(result))
}

fn close(a: &DMatrix<f64>, b: &DMatrix<f64>) -> bool {
    let scale = a.amax().max(b.amax()).max(f64::MIN_POSITIVE);
    a.shape() == b.shape() && a.iter().zip(b.iter()).all(|(x, y)| x == y || (x - y).abs() <= ROUNDING * scale)
}

fn list(values: impl Iterator<Item = f64>) -> Dynamic {
    values.map(Dynamic::from_float).collect::<Array>().into()
}

fn eigen(m: &Matrix) -> Outcome<Map> {
    square(m, "eigen")?;
    factorable(m, "eigen")?;
    let mut result = Map::new();
    if close(&m.0, &m.0.transpose()) {
        let Some(SymmetricEigen { eigenvectors, eigenvalues }) = SymmetricEigen::try_new(m.0.clone(), f64::EPSILON, 10_000) else {
            return fail("The eigenvalues couldn't be worked out.");
        };
        let mut order: Vec<usize> = (0..eigenvalues.len()).collect();
        order.sort_by(|a, b| eigenvalues[*b].total_cmp(&eigenvalues[*a]));
        result.insert("values".into(), list(order.iter().map(|i| eigenvalues[*i])));
        result.insert("vectors".into(), Dynamic::from(Matrix(eigenvectors.select_columns(&order))));
        return Ok(result);
    }
    let Some(schur) = nalgebra::linalg::Schur::try_new(m.0.clone(), f64::EPSILON, 10_000) else {
        return fail("The eigenvalues couldn't be worked out.");
    };
    let mut values: Vec<_> = schur.complex_eigenvalues().iter().copied().collect();
    values.sort_by(|a, b| b.re.total_cmp(&a.re).then(b.im.total_cmp(&a.im)));
    let scale = m.0.amax().max(f64::MIN_POSITIVE);
    let values: Array = values.iter()
                              .map(|v| {
                                  if v.im.abs() <= ROUNDING * scale {
                                      return Dynamic::from_float(v.re);
                                  }
                                  let mut parts = Map::new();
                                  parts.insert("re".into(), Dynamic::from_float(v.re));
                                  parts.insert("im".into(), Dynamic::from_float(v.im));
                                  parts.into()
                              })
                              .collect();
    result.insert("values".into(), values.into());
    Ok(result)
}

fn same_length(a: &Matrix, b: &Matrix, work: &str) -> Outcome<()> {
    if a.0.ncols() != 1 || a.0.shape() != b.0.shape() {
        return fail(format!("`{}` needs two vectors of the same length, not {} and {}.", work, shape(&a.0), shape(&b.0)));
    }
    Ok(())
}

impl Matrix {
    /// For showing it as math. Large ones keep their edges.
    pub fn latex(&self) -> String {
        const SHOWN: usize = 10;
        let places = |length: usize| -> Vec<Option<usize>> {
            if length <= SHOWN {
                return (0..length).map(Some).collect();
            }
            (0..SHOWN - 2).map(Some).chain([None, Some(length - 1)]).collect()
        };
        let columns = places(self.0.ncols());
        let line = |row: &Option<usize>| {
            let cells = columns.iter().map(|column| match (row, column) {
                                          (Some(r), Some(c)) => shown(self.0[(*r, *c)]),
                                          (Some(_), None) => "\\cdots".to_string(),
                                          (None, Some(_)) => "\\vdots".to_string(),
                                          (None, None) => "\\ddots".to_string(),
                                      });
            cells.collect::<Vec<_>>().join(" & ")
        };
        let rows: Vec<String> = places(self.0.nrows()).iter().map(line).collect();
        format!("\\begin{{bmatrix}} {} \\end{{bmatrix}}", rows.join(" \\\\ "))
    }

    /// One column for each list, which must have the same length.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn from_columns(columns: Vec<Vec<f64>>) -> Result<Matrix, String> {
        let (width, height) = (columns.len(), columns.first().map_or(0, Vec::len));
        if width == 0 || height == 0 {
            return Err("A matrix needs at least one row and column, but the table is empty.".to_string());
        }
        if width.saturating_mul(height) > MAX_ENTRIES {
            return Err(format!("A {}×{} matrix is too large. It can have 1,000,000 entries.", height, width));
        }
        Ok(Matrix(DMatrix::from_vec(height, width, columns.concat())))
    }

    pub(crate) fn bytes(&self) -> usize {
        self.0.len() * 8
    }
}

impl std::fmt::Display for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const SHOWN: usize = 20;
        let more = |length: usize| if length > SHOWN { ", …" } else { "" };
        let rows: Vec<String> = self.0
                                    .row_iter()
                                    .take(SHOWN)
                                    .map(|r| {
                                        let values: Vec<String> = r.iter().take(SHOWN).map(|v| format_float(*v)).collect();
                                        format!("[{}{}]", values.join(", "), more(r.len()))
                                    })
                                    .collect();
        write!(f, "[{}{}]", rows.join(", "), more(self.0.nrows()))
    }
}

/// A number to six significant digits, with powers of ten written as math.
fn shown(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    if !value.is_finite() {
        return if value.is_nan() { "\\text{?}".to_string() } else if value > 0.0 { "\\infty".to_string() } else { "-\\infty".to_string() };
    }
    let scientific = format!("{:.5e}", value);
    let (digits, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let trim = |text: &str| if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text.to_string() };
    if (-4..6).contains(&exponent) {
        trim(&format!("{:.*}", (5 - exponent).max(0) as usize, value))
    } else {
        format!("{} \\times 10^{{{}}}", trim(digits), exponent)
    }
}

pub(crate) fn module() -> Shared<Module> {
    let mut m = Module::new();
    m.set_id("linear_algebra");
    m.set_custom_type::<Matrix>("Matrix");
    m.set_native_fn("matrix", |rows: Array| matrix(&rows));
    m.set_native_fn("matrix", |a: NdArray| {
         let values = a.real().or_else(fail)?;
         match *a.shape() {
             [rows, columns] => {
                 size(rows as INT, columns as INT)?;
                 Ok(Matrix(DMatrix::from_row_iterator(rows, columns, values.iter().copied())))
             }
             [_] => fail("A matrix needs 2 dimensions, and this array has one. Use `vector`, or `.reshape([rows, columns])`."),
             _ => fail(format!("A matrix needs 2 dimensions, and this is a {a}. Pick part of it, like `a[0]`.")),
         }
     });
    m.set_native_fn("vector", |values: Dynamic| vector(&values));
    m.set_native_fn("identity", |n: INT| size(n, n).map(|(r, c)| Matrix(DMatrix::identity(r, c))));
    m.set_native_fn("zeros", |r: INT, c: INT| size(r, c).map(|(r, c)| Matrix(DMatrix::zeros(r, c))));
    m.set_native_fn("ones", |r: INT, c: INT| size(r, c).map(|(r, c)| Matrix(DMatrix::from_element(r, c, 1.0))));
    m.set_native_fn("diagonal", |values: Dynamic| {
         let values = vector(&values)?;
         size(values.0.len() as INT, values.0.len() as INT)?;
         Ok(Matrix(DMatrix::from_diagonal(&values.0.column(0).into_owned())))
     });

    // Everything on a matrix works as `m.f()` and `la::f(m)`.
    let f = |name: &str| FuncRegistration::new(name).with_namespace(FnNamespace::Global);
    let getter = |name: &str| FuncRegistration::new_getter(name).with_namespace(FnNamespace::Global);
    getter("rows").set_into_module(&mut m, |a: &mut Matrix| a.0.nrows() as INT);
    getter("columns").set_into_module(&mut m, |a: &mut Matrix| a.0.ncols() as INT);
    let place = |index: INT, length: usize, what: &str| match usize::try_from(index) {
        Ok(i) if i < length => Ok(i),
        _ => fail(format!("There's no {} {}. They're 0 to {}.", what, index, length - 1)),
    };
    f("get").set_into_module(&mut m, move |a: &mut Matrix, r: INT, c: INT| -> Outcome<FLOAT> {
                Ok(a.0[(place(r, a.0.nrows(), "row")?, place(c, a.0.ncols(), "column")?)])
            });
    f("get").set_into_module(&mut m, move |a: &mut Matrix, i: INT| -> Outcome<FLOAT> {
                if a.0.ncols() != 1 {
                    return fail(format!("A {} matrix needs a row and a column, like `m.get(0, 1)`.", shape(&a.0)));
                }
                Ok(a.0[place(i, a.0.nrows(), "value")?])
            });
    f("row").set_into_module(&mut m, move |a: &mut Matrix, r: INT| -> Outcome<Dynamic> { Ok(list(a.0.row(place(r, a.0.nrows(), "row")?).iter().copied())) });
    f("column").set_into_module(&mut m, move |a: &mut Matrix, c: INT| -> Outcome<Dynamic> { Ok(list(a.0.column(place(c, a.0.ncols(), "column")?).iter().copied())) });
    f("to_array").set_into_module(&mut m, |a: &mut Matrix| -> Dynamic {
                     // A vector gives its numbers, a matrix its rows.
                     if a.0.ncols() == 1 { list(a.0.iter().copied()) } else { a.0.row_iter().map(|r| list(r.iter().copied())).collect::<Array>().into() }
                 });

    macro_rules! matching {
        ($op:tt, $name:literal) => {
            f($name).set_into_module(&mut m, |a: Matrix, b: Matrix| {
                if a.0.shape() != b.0.shape() {
                    return fail(format!("`{}` needs two matrices of the same shape, not {} and {}.", $name, shape(&a.0), shape(&b.0)));
                }
                Ok(Matrix(a.0 $op b.0))
            });
        };
    }
    matching!(+, "+");
    matching!(-, "-");
    f("*").set_into_module(&mut m, |a: Matrix, b: Matrix| {
              if a.0.ncols() != b.0.nrows() {
                  return fail(format!("A {} matrix can't be multiplied by a {} one: the first needs as many columns as the second has rows.", shape(&a.0), shape(&b.0)));
              }
              size(a.0.nrows() as INT, b.0.ncols() as INT)?;
              // As much work as multiplying the two largest square matrices that can be factored.
              if a.0.nrows() as f64 * a.0.ncols() as f64 * b.0.ncols() as f64 > (MAX_FACTORED_SIDE as f64).powi(3) {
                  return fail(format!("A {} by {} product is too large.", shape(&a.0), shape(&b.0)));
              }
              Ok(Matrix(a.0 * b.0))
          });
    macro_rules! scalars {
        ($($kind:ty),+) => { $(
            f("*").set_into_module(&mut m, |a: Matrix, k: $kind| Matrix(a.0 * k as f64));
            f("*").set_into_module(&mut m, |k: $kind, a: Matrix| Matrix(a.0 * k as f64));
            f("/").set_into_module(&mut m, |a: Matrix, k: $kind| Matrix(a.0 / k as f64));
        )+ };
    }
    scalars!(INT, FLOAT);
    f("-").set_into_module(&mut m, |a: Matrix| Matrix(-a.0));
    f("**").set_into_module(&mut m, |a: Matrix, n: INT| power(&a, n));
    f("==").set_into_module(&mut m, |a: Matrix, b: Matrix| close(&a.0, &b.0));
    f("!=").set_into_module(&mut m, |a: Matrix, b: Matrix| !close(&a.0, &b.0));

    f("transpose").set_into_module(&mut m, |a: &mut Matrix| Matrix(a.0.transpose()));
    f("trace").set_into_module(&mut m, |a: &mut Matrix| square(a, "trace").map(|()| a.0.trace()));
    f("determinant").set_into_module(&mut m, |a: &mut Matrix| {
                        square(a, "determinant")?;
                        factorable(a, "determinant")?;
                        Ok::<FLOAT, Box<EvalAltResult>>(a.0.determinant())
                    });
    f("inverse").set_into_module(&mut m, |a: &mut Matrix| inverse(a));
    f("rank").set_into_module(&mut m, |a: &mut Matrix| rank(a).map(|r| r as INT));
    // For a matrix, the root of the sum of squares (the Frobenius norm).
    f("norm").set_into_module(&mut m, |a: &mut Matrix| a.0.norm());
    f("dot").set_into_module(&mut m, |a: &mut Matrix, b: Matrix| same_length(a, &b, "dot").map(|()| a.0.dot(&b.0)));
    f("cross").set_into_module(&mut m, |a: &mut Matrix, b: Matrix| {
                  same_length(a, &b, "cross")?;
                  if a.0.nrows() != 3 {
                      return fail(format!("`cross` needs vectors of 3 values, not {}.", a.0.nrows()));
                  }
                  Ok(Matrix(a.0.cross(&b.0)))
              });
    f("normalize").set_into_module(&mut m, |a: &mut Matrix| {
                      let length = a.0.norm();
                      if length == 0.0 { fail("A vector of zeros has no direction.") } else { Ok(Matrix(&a.0 / length)) }
                  });
    f("angle").set_into_module(&mut m, |a: &mut Matrix, b: Matrix| {
                  same_length(a, &b, "angle")?;
                  let lengths = a.0.norm() * b.0.norm();
                  if lengths == 0.0 {
                      return fail("A vector of zeros has no direction.");
                  }
                  Ok((a.0.dot(&b.0) / lengths).clamp(-1.0, 1.0).acos())
              });

    f("solve").set_into_module(&mut m, |a: &mut Matrix, b: Dynamic| solve(a, &b));
    f("least_squares").set_into_module(&mut m, |a: &mut Matrix, b: Dynamic| least_squares(a, &b));

    let parts = |parts: Vec<(&str, DMatrix<f64>)>| -> Map { parts.into_iter().map(|(name, part)| (name.into(), Dynamic::from(Matrix(part)))).collect() };
    f("lu").set_into_module(&mut m, move |a: &mut Matrix| -> Outcome<Map> {
               factorable(a, "lu")?;
               let lu = a.0.clone().lu();
               let mut p = DMatrix::identity(a.0.nrows(), a.0.nrows());
               lu.p().permute_rows(&mut p);
               Ok(parts(vec![("p", p), ("l", lu.l()), ("u", lu.u())]))
           });
    f("qr").set_into_module(&mut m, move |a: &mut Matrix| -> Outcome<Map> {
               factorable(a, "qr")?;
               let qr = a.0.clone().qr();
               Ok(parts(vec![("q", qr.q()), ("r", qr.r())]))
           });
    f("cholesky").set_into_module(&mut m, |a: &mut Matrix| {
                     square(a, "cholesky")?;
                     factorable(a, "cholesky")?;
                     let factored = if close(&a.0, &a.0.transpose()) { Cholesky::new(a.0.clone()) } else { None };
                     factored.map_or_else(|| fail("`cholesky` needs a symmetric matrix whose eigenvalues are all positive."), |c| Ok(Matrix(c.l())))
                 });
    f("svd").set_into_module(&mut m, move |a: &mut Matrix| -> Outcome<Map> {
                factorable(a, "svd")?;
                let (u, values, v_t) = svd(&a.0)?;
                let mut result = parts(vec![("u", u), ("v", v_t.transpose())]);
                result.insert("values".into(), list(values.into_iter()));
                Ok(result)
            });
    f("eigen").set_into_module(&mut m, |a: &mut Matrix| eigen(a));

    f("latex").set_into_module(&mut m, |a: &mut Matrix| a.latex());
    f("to_string").set_into_module(&mut m, |a: &mut Matrix| a.to_string());
    f("to_debug").set_into_module(&mut m, |a: &mut Matrix| a.to_string());
    #[cfg(not(target_arch = "wasm32"))]
    super::table::matrix_functions(&mut m);
    m.build_index();
    m.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = "let a = la::matrix([[4, 1, 2], [1, 3, 0], [2, 0, 5]]);
        let n = la::matrix([[1, 2, 0], [3, 4, 1], [0, 1, 7]]);
        let tall = la::matrix([[1, 0], [1, 1], [1, 2], [1, 3]]);
        let same = la::matrix([[1, 2], [2, 4]]);";

    fn run(code: &str) -> Result<Dynamic, String> {
        let mut engine = crate::parsers::conundrum::rhai::logic_runtime::build_engine(None);
        engine.register_static_module("la", module());
        engine.register_static_module("table", super::super::table::module());
        engine.eval::<Dynamic>(&format!("{DATA}\n{code}")).map_err(|e| e.to_string())
    }

    #[track_caller]
    fn holds(code: &str) {
        assert!(run(code).unwrap_or_else(|e| panic!("{code}: {e}")).as_bool().unwrap(), "{code}");
    }

    #[track_caller]
    fn close(code: &str, expected: f64) {
        let value = run(code).unwrap_or_else(|e| panic!("{code}: {e}"));
        let value = number(&value).unwrap_or_else(|| panic!("{code} gave {value:?}"));
        assert!((value - expected).abs() <= 1e-10, "{code}: {value}, not {expected}");
    }

    #[track_caller]
    fn refuses(code: &str, words: &str) {
        let problem = run(code).map(|v| panic!("{code} gave {v:?}")).unwrap_err();
        assert!(problem.contains(words), "{code}: {problem}");
    }

    #[test]
    fn factors_multiply_back_together() {
        for m in ["a", "n", "tall", "tall.transpose()", "same"] {
            holds(&format!("let f = {m}.qr(); f.q * f.r == {m}"));
            holds(&format!("let f = {m}.lu(); f.p * {m} == f.l * f.u"));
            holds(&format!("let f = {m}.svd(); f.u * la::diagonal(f.values) * f.v.transpose() == {m}"));
            holds(&format!("let f = {m}.svd(); f.values[0] >= f.values[1]"));
        }
        holds("let l = a.cholesky(); l * l.transpose() == a");
        holds("let e = a.eigen(); a * e.vectors == e.vectors * la::diagonal(e.values)");
        holds("a * a.inverse() == la::identity(3)");
        holds("n ** -2 * n * n == la::identity(3)");
        holds("a ** 0 == la::identity(3) && a ** 3 == a * a * a");
    }

    #[test]
    fn solves() {
        holds("n * n.solve([1, 2, 3]) == la::vector([1, 2, 3])");
        holds("la::solve(n, a) == n.inverse() * a");
        holds("tall.least_squares([1, 3, 5, 7]) == la::vector([1, 2])");
        // Of all the closest fits, the smallest.
        holds("same.least_squares([5, 10]) == la::vector([1, 2])");
        close("a.determinant()", 43.0);
        close("same.rank()", 1.0);
        close("n.trace()", 12.0);
    }

    #[test]
    fn vectors() {
        close("la::vector([3, 4]).norm()", 5.0);
        close("la::vector([1, 2, 3]).dot(la::vector([4, 5, 6]))", 32.0);
        holds("la::vector([1, 0, 0]).cross(la::vector([0, 1, 0])) == la::vector([0, 0, 1])");
        close("la::vector([1, 0]).angle(la::vector([0, 2]))", std::f64::consts::FRAC_PI_2);
        close("la::vector([5, 6]).get(1)", 6.0);
        assert_eq!(run("a.row(1)").unwrap().to_string(), run("[1.0, 3.0, 0.0]").unwrap().to_string());
    }

    #[test]
    fn eigenvalues_can_be_complex() {
        let turn = "let e = la::matrix([[0, -1], [1, 0]]).eigen();";
        close(&format!("{turn} e.values[0].im"), 1.0);
        close(&format!("{turn} e.values[1].im"), -1.0);
        holds(&format!("{turn} !(\"vectors\" in e)"));
    }

    #[test]
    fn tables_become_matrices_and_back() {
        let table = "let t = table::from_columns(#{ x: [1, 2], y: [3, 4] });";
        holds(&format!("{table} la::from_table(t) == la::matrix([[1, 3], [2, 4]])"));
        close(&format!("{table} la::from_table(t).to_table([\"p\", \"q\"])[\"q\"][1]"), 4.0);
        holds(&format!("{table} la::vector(t[\"y\"]) == la::vector([3, 4])"));
        refuses("la::from_table(table::from_columns(#{ x: [1, ()] }))", "missing values");
        refuses("la::from_table(table::from_columns(#{ x: [\"a\"] }))", "isn't a column of numbers");
    }

    #[test]
    fn says_what_is_wrong() {
        refuses("a * tall", "3×3 matrix can't be multiplied by a 4×2");
        refuses("a + tall", "not 3×3 and 4×2");
        refuses("same.inverse()", "has no inverse");
        refuses("same.solve([1, 2])", "has no inverse");
        refuses("tall.inverse()", "square matrix, and this one is 4×2");
        refuses("tall.solve([1, 2, 3, 4])", "least_squares");
        refuses("n.cholesky()", "symmetric");
        refuses("la::matrix([[1, 2], [3]])", "same length");
        refuses("la::matrix([])", "at least one row");
        refuses("la::matrix([[1, ()]])", "a missing value");
        refuses("la::zeros(2000, 2000)", "too large");
        refuses("la::zeros(-1, 2)", "at least one row");
        refuses("la::ones(501, 501).determinant()", "up to 500");
        refuses("a.get(3, 0)", "They're 0 to 2");
        refuses("la::vector([0, 0]).normalize()", "no direction");
    }

    #[test]
    fn shows_as_math() {
        let latex = |code: &str| run(code).unwrap().cast::<Matrix>().latex();
        assert_eq!(latex("la::matrix([[1, 0.5], [-2, 1234567]])"),
                   "\\begin{bmatrix} 1 & 0.5 \\\\ -2 & 1.23457 \\times 10^{6} \\end{bmatrix}");
        let large = latex("la::zeros(50, 50)");
        assert!(large.contains("\\ddots") && large.matches("\\\\").count() == 9, "{large}");
    }
}
