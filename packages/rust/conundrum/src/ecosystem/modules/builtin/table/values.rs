//! Between Rhai's values, text and Polars' columns. A table's columns only ever hold whole
//! numbers, decimals, `true`/`false` or text, so the functions here have four cases, not forty.

use polars::prelude::*;
use rhai::{Dynamic, EvalAltResult, FLOAT, INT, Position};

pub(super) type Outcome<T> = Result<T, Box<EvalAltResult>>;

/// An error Rhai shows at the line that called the function.
pub(super) fn fail<T>(message: impl Into<String>) -> Outcome<T> {
    Err(Box::new(EvalAltResult::ErrorRuntime(Dynamic::from(message.into()), Position::NONE)))
}

pub(super) fn polars<T>(result: PolarsResult<T>) -> Outcome<T> {
    result.or_else(|error| fail(error.to_string()))
}

/// How missing values are written in data files.
fn is_missing(cell: &str) -> bool {
    matches!(cell, "" | "NA" | "N/A" | "n/a" | "NaN" | "nan" | "null" | "NULL")
}

/// A number written the usual way. `007` is a code, not a number, and `inf` is a word.
pub(super) fn number(cell: &str) -> Option<f64> {
    let digits = cell.trim_start_matches(['-', '+']);
    let leading_zero = digits.len() > 1 && digits.starts_with('0') && digits.as_bytes()[1].is_ascii_digit();
    let looks_numeric = digits.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if leading_zero || !looks_numeric {
        return None;
    }
    cell.parse().ok().filter(|n: &f64| n.is_finite())
}

/// A column from cells as written: the first of whole numbers, decimals, true/false and text that
/// fits every cell that isn't missing.
pub(super) fn column_from_text<'a>(name: &str, cells: impl Iterator<Item = &'a str> + Clone) -> Series {
    let cells = cells.map(str::trim).map(|cell| (!is_missing(cell)).then_some(cell));
    let present = || cells.clone().flatten();
    if present().next().is_none() {
        return Series::full_null(name.into(), cells.count(), &DataType::String);
    }
    let whole = |cell: &str| number(cell).and_then(|_| cell.parse::<i64>().ok());
    if present().all(|cell| whole(cell).is_some()) {
        return Series::new(name.into(), cells.map(|cell| cell.and_then(whole)).collect::<Vec<_>>());
    }
    if present().all(|cell| number(cell).is_some()) {
        return Series::new(name.into(), cells.map(|cell| cell.and_then(number)).collect::<Vec<_>>());
    }
    let truth = |cell: &str| match cell {
        "true" | "TRUE" | "True" => Some(true),
        "false" | "FALSE" | "False" => Some(false),
        _ => None,
    };
    if present().all(|cell| truth(cell).is_some()) {
        return Series::new(name.into(), cells.map(|cell| cell.and_then(truth)).collect::<Vec<_>>());
    }
    Series::new(name.into(), cells.collect::<Vec<_>>())
}

/// A column from Rhai values, where `()` is missing.
pub(super) fn column_from_values(name: &str, values: &[Dynamic]) -> Outcome<Series> {
    let present = || values.iter().filter(|v| !v.is_unit());
    let is_number = |v: &Dynamic| v.is_int() || v.is_float();
    if present().next().is_none() {
        return Ok(Series::full_null(name.into(), values.len(), &DataType::String));
    }
    if present().all(Dynamic::is_int) {
        return Ok(Series::new(name.into(), values.iter().map(|v| v.as_int().ok()).collect::<Vec<Option<INT>>>()));
    }
    if present().all(is_number) {
        let numbers = values.iter().map(|v| v.as_float().ok().or_else(|| v.as_int().ok().map(|i| i as FLOAT)));
        return Ok(Series::new(name.into(), numbers.map(|n| n.filter(|n| !n.is_nan())).collect::<Vec<Option<FLOAT>>>()));
    }
    if present().all(Dynamic::is_bool) {
        return Ok(Series::new(name.into(), values.iter().map(|v| v.as_bool().ok()).collect::<Vec<_>>()));
    }
    if present().all(|v| v.is_string() || v.is_char()) {
        return Ok(Series::new(name.into(), values.iter().map(|v| (!v.is_unit()).then(|| v.to_string())).collect::<Vec<_>>()));
    }
    let mut kinds: Vec<&str> = present().map(Dynamic::type_name).collect();
    kinds.sort_unstable();
    kinds.dedup();
    fail(format!("A column needs values of one kind, but `{}` has {}.", name, kinds.join(" and ")))
}

/// Any other type Polars can give (counts, dates, 32-bit numbers) as one of the four.
pub(super) fn simplify(column: &Series) -> PolarsResult<Series> {
    let kind = match column.dtype() {
        DataType::Int64 | DataType::Boolean | DataType::String => return Ok(column.clone()),
        DataType::Float64 => {
            // Not a number is the same as missing here.
            let numbers = column.f64()?;
            if !numbers.iter().any(|n| n.is_some_and(f64::is_nan)) {
                return Ok(column.clone());
            }
            let cleaned: Vec<Option<f64>> = numbers.iter().map(|n| n.filter(|n| !n.is_nan())).collect();
            return Ok(Series::new(column.name().clone(), cleaned));
        }
        kind if kind.is_integer() => DataType::Int64,
        kind if kind.is_float() || kind.is_decimal() => DataType::Float64,
        _ => DataType::String,
    };
    // Strict: a number too large for the new type is an error, never a gap.
    column.strict_cast(&kind)
}

/// One cell as a Rhai value.
pub(super) fn cell(column: &Series, row: usize) -> Dynamic {
    match column.get(row) {
        Ok(AnyValue::Int64(n)) => Dynamic::from_int(n),
        Ok(AnyValue::Float64(n)) => Dynamic::from_float(n),
        Ok(AnyValue::Boolean(b)) => Dynamic::from_bool(b),
        Ok(AnyValue::String(s)) => Dynamic::from(s.to_string()),
        Ok(AnyValue::StringOwned(s)) => Dynamic::from(s.to_string()),
        _ => Dynamic::UNIT,
    }
}

/// One cell as text, blank when missing.
pub(super) fn cell_text(column: &Series, row: usize) -> String {
    let value = cell(column, row);
    if value.is_unit() { String::new() } else { value.to_string() }
}

/// A column of numbers, kept whole where it can be.
#[derive(Clone)]
pub(super) enum Numbers {
    Whole(Vec<Option<i64>>),
    Decimal(Vec<Option<f64>>),
}

impl Numbers {
    pub fn of(column: &Series) -> Outcome<Numbers> {
        match column.dtype() {
            DataType::Int64 => Ok(Numbers::Whole(polars(column.i64())?.iter().collect())),
            DataType::Float64 => Ok(Numbers::Decimal(polars(column.f64())?.iter().collect())),
            _ if column.null_count() == column.len() => Ok(Numbers::Decimal(vec![None; column.len()])),
            _ => fail(format!("`{}` isn't a column of numbers. Use `to_numbers()` to read the ones it has.", column.name())),
        }
    }

    pub fn decimals(self) -> Vec<Option<f64>> {
        match self {
            Numbers::Whole(values) => values.into_iter().map(|v| v.map(|v| v as f64)).collect(),
            Numbers::Decimal(values) => values,
        }
    }
}

/// A column of decimals. Not a number becomes missing.
pub(super) fn decimals(name: &PlSmallStr, values: impl Iterator<Item = Option<f64>>) -> Series {
    Series::new(name.clone(), values.map(|v| v.filter(|v| !v.is_nan())).collect::<Vec<_>>())
}

/// Pairs two columns by row. A column of one value goes with every row of the other.
fn paired<T: Copy>(a: &[T], b: &[T]) -> Outcome<Vec<(T, T)>> {
    match (a.len(), b.len()) {
        (n, m) if n == m => Ok(a.iter().copied().zip(b.iter().copied()).collect()),
        (_, 1) => Ok(a.iter().map(|x| (*x, b[0])).collect()),
        (1, _) => Ok(b.iter().map(|y| (a[0], *y)).collect()),
        (n, m) => fail(format!("The columns have different lengths, {} and {}.", n, m)),
    }
}

pub(super) fn arithmetic(op: &str, a: &Series, b: &Series) -> Outcome<Series> {
    let name = if a.len() == 1 && b.len() != 1 { b.name() } else { a.name() };
    let (left, right) = (Numbers::of(a)?, Numbers::of(b)?);
    if let (Numbers::Whole(x), Numbers::Whole(y)) = (&left, &right) {
        let whole: fn(i64, i64) -> Option<i64> = match op {
            "+" => i64::checked_add,
            "-" => i64::checked_sub,
            "*" => i64::checked_mul,
            _ => |_, _| None,
        };
        let pairs = paired(x, y)?;
        let results: Vec<Option<Option<i64>>> = pairs.iter()
                                                     .map(|pair| match pair {
                                                         (Some(x), Some(y)) => whole(*x, *y).map(Some),
                                                         _ => Some(None),
                                                     })
                                                     .collect();
        // Division, powers, and results too large for a whole number go on as decimals.
        if matches!(op, "+" | "-" | "*") && results.iter().all(Option::is_some) {
            return Ok(Series::new(name.clone(), results.into_iter().flatten().collect::<Vec<_>>()));
        }
    }
    let decimal: fn(f64, f64) -> f64 = match op {
        "+" => |x, y| x + y,
        "-" => |x, y| x - y,
        "*" => |x, y| x * y,
        "/" => |x, y| x / y,
        "%" => |x, y| x % y,
        "**" => f64::powf,
        _ => return fail(format!("Columns don't have `{}`.", op)),
    };
    let pairs = paired(&left.decimals(), &right.decimals())?;
    Ok(decimals(name, pairs.into_iter().map(|(x, y)| Some(decimal(x?, y?)))))
}

pub(super) fn compare(op: &str, a: &Series, b: &Series) -> Outcome<Series> {
    use std::cmp::Ordering;

    fn results<T: Copy>(op: &str, a: &[Option<T>], b: &[Option<T>], order: impl Fn(T, T) -> Option<Ordering>) -> Outcome<Vec<Option<bool>>> {
        let holds = |o: Ordering| match op {
            "==" => o.is_eq(),
            "!=" => o.is_ne(),
            ">" => o.is_gt(),
            ">=" => o.is_ge(),
            "<" => o.is_lt(),
            _ => o.is_le(),
        };
        Ok(paired(a, b)?.into_iter().map(|(x, y)| order(x?, y?).map(holds)).collect())
    }

    let name = if a.len() == 1 && b.len() != 1 { b.name() } else { a.name() };
    let is_number = |c: &Series| matches!(c.dtype(), DataType::Int64 | DataType::Float64);
    let values = match (a.dtype(), b.dtype()) {
        (DataType::Int64, DataType::Int64) => {
            let (x, y): (Vec<_>, Vec<_>) = (polars(a.i64())?.iter().collect(), polars(b.i64())?.iter().collect());
            results(op, &x, &y, |x, y| Some(x.cmp(&y)))?
        }
        _ if is_number(a) && is_number(b) => {
            results(op, &Numbers::of(a)?.decimals(), &Numbers::of(b)?.decimals(), |x, y| x.partial_cmp(&y))?
        }
        (DataType::String, DataType::String) => {
            let (x, y): (Vec<_>, Vec<_>) = (polars(a.str())?.iter().collect(), polars(b.str())?.iter().collect());
            results(op, &x, &y, |x, y| Some(x.cmp(y)))?
        }
        (DataType::Boolean, DataType::Boolean) => {
            let (x, y): (Vec<_>, Vec<_>) = (polars(a.bool())?.iter().collect(), polars(b.bool())?.iter().collect());
            results(op, &x, &y, |x, y| Some(x.cmp(&y)))?
        }
        _ => return fail(format!("`{}` has {}, which can't be compared with {}.", name, kind(a), kind(b))),
    };
    Ok(Series::new(name.clone(), values))
}

/// What a column holds, in words.
pub(super) fn kind(column: &Series) -> &'static str {
    match column.dtype() {
        DataType::Int64 | DataType::Float64 => "numbers",
        DataType::Boolean => "true/false",
        _ => "text",
    }
}
