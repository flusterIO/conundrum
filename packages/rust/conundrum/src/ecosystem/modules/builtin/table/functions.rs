//! What `table` offers in Rhai.

use polars::prelude::*;
use rhai::{Array, Dynamic, FLOAT, FnNamespace, FnPtr, FuncRegistration, INT, Map, Module, NativeCallContext, Shared};

use super::{
    Table, TableColumn, message,
    sql::run_sql,
    values::{
        Numbers, Outcome, arithmetic, cell, column_from_text, column_from_values, compare, decimals, fail, kind, number, polars,
        simplify,
    },
};
use crate::{
    ecosystem::{datasets::dataset::Dataset, modules::module_session::dataset_in},
    parsers::conundrum::rhai::logic_runtime::round_to,
};

/// The most rows `transpose` turns into columns.
const MAX_TRANSPOSED_ROWS: usize = 1_000;

impl Table {
    fn new(columns: Vec<Series>) -> Outcome<Table> {
        let height = columns.first().map_or(0, |c| c.len());
        if let Some(odd) = columns.iter().find(|c| c.len() != height) {
            return fail(format!("`{}` has {} rows, but `{}` has {}.", odd.name(), odd.len(), columns[0].name(), height));
        }
        polars(DataFrame::new(height, columns.into_iter().map(Column::from).collect())).map(Table)
    }

    /// A result from Polars, with its columns made one of the four kinds.
    fn simplified(frame: DataFrame) -> Outcome<Table> {
        let columns = frame.columns().iter().map(|c| simplify(c.as_materialized_series()));
        Table::new(polars(columns.collect::<PolarsResult<Vec<_>>>())?)
    }

    pub(crate) fn from_dataset(dataset: &Dataset) -> Outcome<Table> {
        Table::new(dataset.columns
                          .iter()
                          .map(|c| column_from_text(&c.name, c.values.iter().map(String::as_str)))
                          .collect())
    }

    fn names(&self) -> Vec<String> {
        self.0.get_column_names().iter().map(|n| n.to_string()).collect()
    }

    fn column(&self, name: &str) -> Outcome<Series> {
        match self.0.column(name) {
            Ok(column) => Ok(column.as_materialized_series().clone()),
            Err(_) => fail(format!("There's no column `{}`. The columns are `{}`.", name, self.names().join("`, `"))),
        }
    }

    fn with(&self, name: &str, column: Series) -> Outcome<Table> {
        let height = self.0.height();
        let column = match column.len() {
            // One value fills the whole column.
            1 if height != 1 && self.0.width() > 0 => column.new_from_index(0, height),
            n if n == height || self.0.width() == 0 => column,
            n => return fail(format!("`{}` has {} values, but the table has {} rows.", name, n, height)),
        };
        let mut frame = self.0.clone();
        polars(frame.with_column(column.with_name(name.into()).into()))?;
        Ok(Table(frame))
    }

    fn row(&self, index: usize) -> Map {
        self.series().iter().map(|c| (c.name().as_str().into(), cell(c, index))).collect()
    }

    fn keep(&self, mask: &Series) -> Outcome<Table> {
        let Ok(mask) = mask.bool() else {
            return fail("`filter` needs a true/false column, like `t[\"v\"] > 10`.");
        };
        if mask.len() != self.0.height() {
            return fail(format!("The condition has {} rows, but the table has {}.", mask.len(), self.0.height()));
        }
        polars(self.0.filter(mask)).map(Table)
    }
}

fn names_from(value: &Array) -> Outcome<Vec<String>> {
    value.iter()
         .map(|name| {
             name.clone().into_string().or_else(|kind| fail(format!("Column names are text, but there's a {} in the list.", kind)))
         })
         .collect()
}

/// A column from what `t["v"] = …` was given.
fn column_from(name: &str, value: Dynamic) -> Outcome<Series> {
    if let Some(column) = value.read_lock::<TableColumn>() {
        return Ok(column.0.clone());
    }
    match value.try_cast_result::<Array>() {
        Ok(values) => column_from_values(name, &values),
        Err(value) => column_from_values(name, &[value]),
    }
}

/// `n` as a count of rows.
fn count(n: INT) -> usize {
    usize::try_from(n).unwrap_or(0)
}

/// The place in `length` that `index` means, where -1 is the last.
fn position(index: INT, length: usize) -> Outcome<usize> {
    let place = if index < 0 { index + length as INT } else { index };
    match usize::try_from(place) {
        Ok(place) if place < length => Ok(place),
        _ => fail(format!("There's no row {}. The rows are 0 to {}.", index, length.saturating_sub(1))),
    }
}

/// A Rhai number that's missing when there is none.
fn optional(value: Option<f64>) -> Dynamic {
    value.filter(|v| !v.is_nan()).map_or(Dynamic::UNIT, Dynamic::from_float)
}

pub(crate) fn module() -> Shared<Module> {
    let mut m = Module::new();
    m.set_id("table");
    m.set_custom_type::<Table>("Table");
    m.set_custom_type::<TableColumn>("Column");
    reading(&mut m);
    tables(&mut m);
    columns(&mut m);
    m.build_index();
    m.into()
}

/// A method or operator, which works without the module's name.
fn method(name: &str) -> FuncRegistration {
    FuncRegistration::new(name).with_namespace(FnNamespace::Global)
}

fn reading(m: &mut Module) {
    // `true`: these read datasets, so they're never worked out while compiling.
    FuncRegistration::new("read").with_volatility(true).set_into_module(m, |context: NativeCallContext, name: &str| {
                                                           let dataset = dataset_in(&context, name).or_else(fail)?;
                                                           Table::from_dataset(&dataset.dataset)
                                                       });
    m.set_native_fn("from_csv", |text: &str| match Dataset::from_delimited("csv", text, b',') {
        Ok(dataset) => Table::from_dataset(&dataset),
        Err(error) => fail(error.to_string()),
    });
    m.set_native_fn("from_columns", |columns: Map| {
         Table::new(columns.into_iter().map(|(name, value)| column_from(&name, value)).collect::<Outcome<_>>()?)
     });
    m.set_native_fn("from_rows", |rows: Array| {
         let mut names: Vec<String> = Vec::new();
         let mut maps = Vec::with_capacity(rows.len());
         for row in rows {
             let Some(map) = row.try_cast::<Map>() else {
                 return fail("`from_rows` needs a list of maps, like `[#{ t: 1, v: 3 }]`.");
             };
             for name in map.keys() {
                 if !names.iter().any(|n| n == name.as_str()) {
                     names.push(name.to_string());
                 }
             }
             maps.push(map);
         }
         Table::new(names.iter()
                         .map(|name| {
                             let values: Vec<Dynamic> = maps.iter().map(|m| m.get(name.as_str()).cloned().unwrap_or_default()).collect();
                             column_from_values(name, &values)
                         })
                         .collect::<Outcome<_>>()?)
     });
}

fn tables(m: &mut Module) {
    let getter = |name: &str| FuncRegistration::new_getter(name).with_namespace(FnNamespace::Global);
    getter("rows").set_into_module(m, |t: &mut Table| t.0.height() as INT);
    getter("columns").set_into_module(m, |t: &mut Table| t.names().into_iter().map(Dynamic::from).collect::<Array>());
    FuncRegistration::new_index_getter().with_namespace(FnNamespace::Global)
                                        .set_into_module(m, |t: &mut Table, name: &str| t.column(name).map(TableColumn));
    FuncRegistration::new_index_setter().with_namespace(FnNamespace::Global)
                                        .set_into_module(m, |t: &mut Table, name: &str, value: Dynamic| -> Outcome<()> {
                                            *t = t.with(name, column_from(name, value)?)?;
                                            Ok(())
                                        });
    method("with_column").set_into_module(m, |t: &mut Table, name: &str, value: Dynamic| t.with(name, column_from(name, value)?));
    method("select").set_into_module(m, |t: &mut Table, names: Array| {
                        Table::new(names_from(&names)?.iter().map(|name| t.column(name)).collect::<Outcome<_>>()?)
                    });
    let without = |t: &Table, names: &[String]| {
        for name in names {
            t.column(name)?;
        }
        Table::new(t.series().into_iter().filter(|c| !names.iter().any(|n| n == c.name().as_str())).collect())
    };
    method("drop").set_into_module(m, move |t: &mut Table, name: &str| without(t, &[name.to_string()]));
    method("drop").set_into_module(m, move |t: &mut Table, names: Array| without(t, &names_from(&names)?));
    method("rename").set_into_module(m, |t: &mut Table, old: &str, new: &str| {
                        t.column(old)?;
                        if old != new && t.0.column(new).is_ok() {
                            return fail(format!("There's a column `{}` already.", new));
                        }
                        let mut frame = t.0.clone();
                        polars(frame.rename(old, new.into()))?;
                        Ok(Table(frame))
                    });
    method("head").set_into_module(m, |t: &mut Table, n: INT| Table(t.0.head(Some(count(n)))));
    method("tail").set_into_module(m, |t: &mut Table, n: INT| Table(t.0.tail(Some(count(n)))));
    method("slice").set_into_module(m, |t: &mut Table, start: INT, n: INT| Table(t.0.slice(start, count(n))));
    method("filter").set_into_module(m, |t: &mut Table, mask: TableColumn| t.keep(&mask.0));
    method("filter").set_into_module(m, |context: NativeCallContext, t: &mut Table, test: FnPtr| {
                        let mut kept = Vec::with_capacity(t.0.height());
                        for row in 0..t.0.height() {
                            kept.push(test.call_within_context::<bool>(&context, (t.row(row),))?);
                        }
                        t.keep(&Series::new("kept".into(), kept))
                    });
    let sort = |t: &Table, by: Vec<String>, descending: bool| {
        for name in &by {
            t.column(name)?;
        }
        let options = SortMultipleOptions::default().with_order_descending(descending)
                                                    .with_nulls_last(true)
                                                    .with_maintain_order(true);
        polars(t.0.sort(by, options)).map(Table)
    };
    method("sort").set_into_module(m, move |t: &mut Table, by: &str| sort(t, vec![by.to_string()], false));
    method("sort").set_into_module(m, move |t: &mut Table, by: &str, descending: bool| sort(t, vec![by.to_string()], descending));
    method("sort").set_into_module(m, move |t: &mut Table, by: Array| sort(t, names_from(&by)?, false));
    method("sort").set_into_module(m, move |t: &mut Table, by: Array, descending: bool| sort(t, names_from(&by)?, descending));
    method("unique").set_into_module(m, |t: &mut Table| {
                        polars(t.0.unique_stable(None, UniqueKeepStrategy::First, None)).map(Table)
                    });
    method("drop_missing").set_into_module(m, |t: &mut Table| polars(t.0.drop_nulls::<String>(None)).map(Table));
    method("fill_missing").set_into_module(m, |t: &mut Table, value: Dynamic| {
                              // Only the columns the value fits: a number doesn't belong among words.
                              let filler = column_from("value", value)?;
                              Table::new(t.series().iter().map(|c| if kind(c) == kind(&filler) { fill(c, &filler) } else { Ok(c.clone()) }).collect::<Outcome<_>>()?)
                          });
    let join = |t: &Table, other: Table, on: &str, how: &str| {
        let how = match how {
            "inner" => JoinType::Inner,
            "left" => JoinType::Left,
            "full" => JoinType::Full,
            _ => return fail(format!("`{}` isn't a kind of join. Use \"inner\", \"left\" or \"full\".", how)),
        };
        let (a, b) = (t.column(on)?, other.column(on)?);
        if a.dtype() != b.dtype() {
            return fail(format!("`{}` has {} in one table and {} in the other.", on, kind(&a), kind(&b)));
        }
        let args = JoinArgs::new(how).with_coalesce(JoinCoalesce::CoalesceColumns);
        let args = JoinArgs { maintain_order: MaintainOrderJoin::LeftRight, ..args };
        let joined = t.0.clone().lazy().join(other.0.lazy(), [col(on)], [col(on)], args).collect();
        Table::simplified(polars(joined)?)
    };
    method("join").set_into_module(m, move |t: &mut Table, other: Table, on: &str| join(t, other, on, "inner"));
    method("join").set_into_module(m, move |t: &mut Table, other: Table, on: &str, how: &str| join(t, other, on, how));
    method("append").set_into_module(m, |t: &mut Table, other: Table| {
                        let mut mine = t.names();
                        let mut theirs = other.names();
                        mine.sort();
                        theirs.sort();
                        if mine != theirs {
                            return fail(format!("The tables have different columns: `{}` and `{}`.", t.names().join("`, `"), other.names().join("`, `")));
                        }
                        let joined = t.series().into_iter().map(|a| {
                                                                let b = other.column(a.name())?;
                                                                let (a, b) = same_kind(a, b)?;
                                                                let mut both = a;
                                                                polars(both.append(&b))?;
                                                                Ok(both.rechunk())
                                                            });
                        Table::new(joined.collect::<Outcome<_>>()?)
                    });
    let group = |t: &Table, by: Vec<String>, wanted: Map| {
        for name in &by {
            t.column(name)?;
        }
        let mut results = Vec::new();
        for (name, how) in &wanted {
            let column = t.column(name)?;
            let how = how.clone().into_string().unwrap_or_default();
            if matches!(how.as_str(), "sum" | "mean" | "median" | "std") {
                Numbers::of(&column)?;
            }
            let value = col(name.as_str());
            results.push(match how.as_str() {
                       "sum" => value.sum(),
                       "mean" => value.mean(),
                       "median" => value.median(),
                       "min" => value.min(),
                       "max" => value.max(),
                       "std" => value.std(1),
                       "count" => value.count(),
                       "first" => value.first(),
                       "last" => value.last(),
                       other => {
                           return fail(format!("`{}` can't summarize a group. Use sum, mean, median, min, max, std, count, first or last.", other));
                       }
                   });
        }
        let keys: Vec<Expr> = by.iter().map(|name| col(name.as_str())).collect();
        Table::simplified(polars(t.0.clone().lazy().group_by_stable(keys).agg(results).collect())?)
    };
    method("group_by").set_into_module(m, move |t: &mut Table, by: &str, wanted: Map| group(t, vec![by.to_string()], wanted));
    method("group_by").set_into_module(m, move |t: &mut Table, by: Array, wanted: Map| group(t, names_from(&by)?, wanted));
    let transpose = |t: &Table, names: Option<&str>| {
        if t.0.height() > MAX_TRANSPOSED_ROWS {
            return fail(format!("`transpose` makes a column from each row, for at most {} rows. This table has {}.", MAX_TRANSPOSED_ROWS, t.0.height()));
        }
        let headers: Vec<String> = match names {
            Some(name) => {
                let column = t.column(name)?;
                (0..column.len()).map(|row| super::values::cell_text(&column, row)).collect()
            }
            None => (1..=t.0.height()).map(|row| format!("row_{}", row)).collect(),
        };
        let rows: Vec<Series> = t.series().into_iter().filter(|c| names != Some(c.name().as_str())).collect();
        let first = Series::new("column".into(), rows.iter().map(|c| c.name().to_string()).collect::<Vec<_>>());
        let mut columns = vec![first];
        for (row, header) in headers.iter().enumerate() {
            if header.is_empty() || columns.iter().any(|c| c.name().as_str() == header) {
                return fail(format!("`transpose` needs a different name for each column, but `{}` is repeated or blank.", header));
            }
            let values: Vec<Dynamic> = rows.iter().map(|c| cell(c, row)).collect();
            // A row can mix kinds; then the new column is text.
            let column = column_from_values(header, &values).unwrap_or_else(|_| {
                             let text = values.iter().map(|v| (!v.is_unit()).then(|| v.to_string()));
                             Series::new(header.as_str().into(), text.collect::<Vec<_>>())
                         });
            columns.push(column);
        }
        Table::new(columns)
    };
    method("transpose").set_into_module(m, move |t: &mut Table| transpose(t, None));
    method("transpose").set_into_module(m, move |t: &mut Table, names: &str| transpose(t, Some(names)));
    method("describe").set_into_module(m, |t: &mut Table| {
                          let labels = ["count", "missing", "mean", "std", "min", "median", "max"];
                          let mut columns = vec![Series::new("statistic".into(), labels.to_vec())];
                          for column in t.series().iter().filter(|c| kind(c) == "numbers") {
                              let present = column.len() - column.null_count();
                              columns.push(decimals(column.name(),
                                                    [Some(present as f64), Some(column.null_count() as f64), column.mean(), column.std(1),
                                                     extreme(column, f64::min)?, column.median(), extreme(column, f64::max)?].into_iter()));
                          }
                          Table::new(columns)
                      });
    method("sql").with_volatility(true).set_into_module(m, |context: NativeCallContext, t: &mut Table, query: &str| {
                                           sql_on(query, Some(t), |name| Table::from_dataset(&dataset_in(&context, name)?.dataset).map_err(|e| message(*e))).or_else(fail)
                                       });
    method("row").set_into_module(m, |t: &mut Table, index: INT| Ok::<_, Box<rhai::EvalAltResult>>(t.row(position(index, t.0.height())?)));
    method("to_rows").set_into_module(m, |t: &mut Table| (0..t.0.height()).map(|row| Dynamic::from_map(t.row(row))).collect::<Array>());
    method("to_csv").set_into_module(m, |t: &mut Table| t.to_csv(usize::MAX));
    let describe = |t: &mut Table| format!("Table ({} rows: {})", t.0.height(), t.names().join(", "));
    method("to_string").set_into_module(m, describe);
    method("to_debug").set_into_module(m, describe);
}

/// Runs SQL where `self` is `table`, and other names are datasets.
pub(crate) fn sql_on(query: &str,
                     table: Option<&Table>,
                     dataset: impl Fn(&str) -> Result<Table, String>)
                     -> Result<Table, String> {
    let frame = run_sql(query, |name| match (name, table) {
        ("self", Some(table)) => Ok(table.0.clone()),
        _ => dataset(name).map(|t| t.0),
    });
    Table::simplified(frame?).map_err(|e| message(*e))
}

/// Two columns that can be joined end to end: numbers together become decimals if either is, and a
/// column with nothing in it goes with anything.
fn same_kind(a: Series, b: Series) -> Outcome<(Series, Series)> {
    if a.dtype() == b.dtype() {
        return Ok((a, b));
    }
    let empty = |c: &Series| c.null_count() == c.len();
    let target = if empty(&a) {
        b.dtype().clone()
    } else if empty(&b) {
        a.dtype().clone()
    } else if kind(&a) == "numbers" && kind(&b) == "numbers" {
        DataType::Float64
    } else {
        return fail(format!("`{}` has {} in one table and {} in the other.", a.name(), kind(&a), kind(&b)));
    };
    Ok((polars(a.cast(&target))?, polars(b.cast(&target))?))
}

/// `column` with its missing values replaced by the one in `filler`.
fn fill(column: &Series, filler: &Series) -> Outcome<Series> {
    if filler.len() != 1 {
        return fail("`fill_missing` needs one value.");
    }
    let (column, filler) = same_kind(column.clone(), filler.clone())?;
    let missing = column.is_null();
    polars(filler.new_from_index(0, column.len()).zip_with(&missing, &column)).map(|c| c.with_name(column.name().clone()))
}

fn extreme(column: &Series, pick: fn(f64, f64) -> f64) -> Outcome<Option<f64>> {
    Ok(Numbers::of(column)?.decimals().into_iter().flatten().reduce(pick))
}

fn columns(m: &mut Module) {
    // Every operator, between columns and with a single value on either side.
    macro_rules! operators {
        ($work:ident: $($op:literal)+) => { $(
            method($op).set_into_module(m, |a: TableColumn, b: TableColumn| $work($op, &a.0, &b.0).map(TableColumn));
            operators!(@with $work, $op, INT);
            operators!(@with $work, $op, FLOAT);
        )+ };
        (@with $work:ident, $op:literal, $value:ty) => {
            method($op).set_into_module(m, |a: TableColumn, b: $value| $work($op, &a.0, &Series::new("".into(), [b])).map(TableColumn));
            method($op).set_into_module(m, |a: $value, b: TableColumn| $work($op, &Series::new("".into(), [a]), &b.0).map(TableColumn));
        };
    }
    operators!(arithmetic: "+" "-" "*" "/" "%" "**");
    operators!(compare: "==" "!=" ">" ">=" "<" "<=");
    macro_rules! compare_with {
        ($value:ty: $($op:literal)+) => { $(
            method($op).set_into_module(m, |a: TableColumn, b: $value| compare($op, &a.0, &Series::new("".into(), [b])).map(TableColumn));
            method($op).set_into_module(m, |a: $value, b: TableColumn| compare($op, &Series::new("".into(), [a]), &b.0).map(TableColumn));
        )+ };
    }
    compare_with!(&str: "==" "!=" ">" ">=" "<" "<=");
    compare_with!(bool: "==" "!=");
    method("-").set_into_module(m, |a: TableColumn| arithmetic("-", &Series::new("".into(), [0i64]), &a.0).map(TableColumn));

    fn both(a: &Series, b: &Series, work: fn(bool, bool) -> bool) -> Outcome<TableColumn> {
        let (Ok(x), Ok(y)) = (a.bool(), b.bool()) else {
            return fail("`&` and `|` need true/false columns, like `(t[\"a\"] > 1) & (t[\"b\"] < 5)`.");
        };
        if x.len() != y.len() {
            return fail(format!("The columns have different lengths, {} and {}.", x.len(), y.len()));
        }
        let values: Vec<Option<bool>> = x.iter().zip(y.iter()).map(|(x, y)| Some(work(x?, y?))).collect();
        Ok(TableColumn(Series::new(a.name().clone(), values)))
    }
    method("&").set_into_module(m, |a: TableColumn, b: TableColumn| both(&a.0, &b.0, |x, y| x & y));
    method("|").set_into_module(m, |a: TableColumn, b: TableColumn| both(&a.0, &b.0, |x, y| x | y));
    method("!").set_into_module(m, |a: TableColumn| match a.0.bool() {
                   Ok(values) => Ok(TableColumn(Series::new(a.0.name().clone(), values.iter().map(|v| v.map(|v| !v)).collect::<Vec<_>>()))),
                   Err(_) => fail("`!` needs a true/false column."),
               });

    macro_rules! number_functions {
        ($($name:literal => $work:expr),+ $(,)?) => { $(
            method($name).set_into_module(m, |c: &mut TableColumn| {
                let work: fn(f64) -> f64 = $work;
                Ok::<_, Box<rhai::EvalAltResult>>(TableColumn(decimals(c.0.name(), Numbers::of(&c.0)?.decimals().into_iter().map(|v| v.map(work)))))
            });
        )+ };
    }
    number_functions!("sin" => f64::sin, "cos" => f64::cos, "tan" => f64::tan, "asin" => f64::asin, "acos" => f64::acos,
                      "atan" => f64::atan, "sinh" => f64::sinh, "cosh" => f64::cosh, "tanh" => f64::tanh, "exp" => f64::exp,
                      "ln" => f64::ln, "log" => f64::log10, "sqrt" => f64::sqrt, "floor" => f64::floor, "ceiling" => f64::ceil);
    method("abs").set_into_module(m, |c: &mut TableColumn| match Numbers::of(&c.0)? {
                     Numbers::Whole(values) => Ok::<_, Box<rhai::EvalAltResult>>(TableColumn(Series::new(c.0.name().clone(), values.into_iter().map(|v| v.map(i64::saturating_abs)).collect::<Vec<_>>()))),
                     Numbers::Decimal(values) => Ok(TableColumn(decimals(c.0.name(), values.into_iter().map(|v| v.map(f64::abs))))),
                 });
    method("round").set_into_module(m, |c: &mut TableColumn, places: INT| {
                       Ok::<_, Box<rhai::EvalAltResult>>(TableColumn(decimals(c.0.name(), Numbers::of(&c.0)?.decimals().into_iter().map(|v| v.map(|v| round_to(v, places))))))
                   });

    macro_rules! summaries {
        ($($name:literal => $work:expr),+ $(,)?) => { $(
            method($name).set_into_module(m, |c: &mut TableColumn| -> Outcome<Dynamic> {
                Numbers::of(&c.0)?;
                let work: fn(&Series) -> Option<f64> = $work;
                Ok(optional(work(&c.0)))
            });
        )+ };
    }
    summaries!("mean" => |c| c.mean(), "median" => |c| c.median(), "std" => |c| c.std(1));
    method("sum").set_into_module(m, |c: &mut TableColumn| -> Outcome<Dynamic> {
                     let decimal = |c: &Series| Ok(Dynamic::from_float(Numbers::of(c)?.decimals().into_iter().flatten().sum()));
                     match Numbers::of(&c.0)? {
                         Numbers::Whole(values) => match values.into_iter().flatten().try_fold(0i64, i64::checked_add) {
                             Some(sum) => Ok(Dynamic::from_int(sum)),
                             None => decimal(&c.0),
                         },
                         Numbers::Decimal(_) => decimal(&c.0),
                     }
                 });
    let edge = |c: &Series, last: bool| -> Outcome<Dynamic> {
        let present = c.drop_nulls();
        let sorted = polars(present.sort(SortOptions::default()))?;
        Ok(if sorted.is_empty() { Dynamic::UNIT } else { cell(&sorted, if last { sorted.len() - 1 } else { 0 }) })
    };
    method("min").set_into_module(m, move |c: &mut TableColumn| edge(&c.0, false));
    method("max").set_into_module(m, move |c: &mut TableColumn| edge(&c.0, true));
    method("cumsum").set_into_module(m, |c: &mut TableColumn| {
                        let mut sum = 0.0;
                        let values = Numbers::of(&c.0)?.decimals().into_iter().map(|v| {
                                                                                  sum += v?;
                                                                                  Some(sum)
                                                                              });
                        Ok::<_, Box<rhai::EvalAltResult>>(TableColumn(decimals(c.0.name(), values.collect::<Vec<_>>().into_iter())))
                    });
    let getter = |name: &str| FuncRegistration::new_getter(name).with_namespace(FnNamespace::Global);
    getter("name").set_into_module(m, |c: &mut TableColumn| c.0.name().to_string());
    getter("len").set_into_module(m, |c: &mut TableColumn| c.0.len() as INT);
    method("len").set_into_module(m, |c: &mut TableColumn| c.0.len() as INT);
    method("count").set_into_module(m, |c: &mut TableColumn| (c.0.len() - c.0.null_count()) as INT);
    method("unique").set_into_module(m, |c: &mut TableColumn| polars(c.0.unique_stable()).map(TableColumn));
    method("is_missing").set_into_module(m, |c: &mut TableColumn| TableColumn(c.0.is_null().into_series().with_name(c.0.name().clone())));
    method("fill_missing").set_into_module(m, |c: &mut TableColumn, value: Dynamic| fill(&c.0, &column_from("value", value)?).map(TableColumn));
    method("to_numbers").set_into_module(m, |c: &mut TableColumn| match c.0.dtype() {
                            DataType::String => {
                                let numbers: Vec<Option<f64>> = polars(c.0.str())?.iter().map(|v| v.and_then(|v| number(v.trim()))).collect();
                                Ok(TableColumn(Series::new(c.0.name().clone(), numbers)))
                            }
                            DataType::Boolean => polars(c.0.cast(&DataType::Int64)).map(TableColumn),
                            _ => Ok(c.clone()),
                        });
    method("to_text").set_into_module(m, |c: &mut TableColumn| {
                         let text = (0..c.0.len()).map(|row| Some(cell(&c.0, row)).filter(|v| !v.is_unit()).map(|v| v.to_string()));
                         TableColumn(Series::new(c.0.name().clone(), text.collect::<Vec<_>>()))
                     });
    method("to_array").set_into_module(m, |c: &mut TableColumn| (0..c.0.len()).map(|row| cell(&c.0, row)).collect::<Array>());
    method("map").set_into_module(m, |context: NativeCallContext, c: &mut TableColumn, work: FnPtr| {
                     let mut values = Vec::with_capacity(c.0.len());
                     for row in 0..c.0.len() {
                         values.push(work.call_within_context::<Dynamic>(&context, (cell(&c.0, row),))?);
                     }
                     column_from_values(c.0.name(), &values).map(TableColumn)
                 });
    FuncRegistration::new_index_getter().with_namespace(FnNamespace::Global)
                                        .set_into_module(m, |c: &mut TableColumn, index: INT| {
                                            Ok::<_, Box<rhai::EvalAltResult>>(cell(&c.0, position(index, c.0.len())?))
                                        });
    let describe = |c: &mut TableColumn| {
        let shown: Vec<String> = (0..c.0.len().min(20)).map(|row| cell(&c.0, row).to_string()).collect();
        let more = if c.0.len() > 20 { ", …" } else { "" };
        format!("[{}{}]", shown.join(", "), more)
    };
    method("to_string").set_into_module(m, describe);
    method("to_debug").set_into_module(m, describe);
}
