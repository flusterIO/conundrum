//! `import "table" as table;`: tables of data in `<Logic>` blocks, on Polars.
//!
//! Every function gives a new table. Only `t["v"] = …` changes one, and only in the variable it's
//! written on. Nothing here changes a saved dataset.
mod functions;
mod sql;
#[cfg(test)]
mod tests;
mod values;

use polars::prelude::*;

pub(crate) use functions::{module, sql_on};

/// How many rows a block that ends in a table shows.
pub(crate) const SHOWN_ROWS: usize = 20;

/// A table. Copying one is cheap: columns are shared until they change.
#[derive(Clone, Debug)]
pub struct Table(pub(crate) DataFrame);

/// One column of a table, or one worked out from others.
#[derive(Clone, Debug)]
pub struct TableColumn(pub(crate) Series);

impl Table {
    /// The first `limit` rows as text, header first.
    pub fn to_csv(&self, limit: usize) -> String {
        let columns = self.series();
        let mut lines = vec![columns.iter().map(|c| csv_cell(c.name())).collect::<Vec<_>>().join(",")];
        for row in 0..self.0.height().min(limit) {
            lines.push(columns.iter().map(|c| csv_cell(&values::cell_text(c, row))).collect::<Vec<_>>().join(","));
        }
        lines.join("\n")
    }

    /// How a block shows one as text: its first rows, or inside a list just its size and columns.
    pub(crate) fn shown(&self, nested: bool) -> String {
        let names = self.0.get_column_names().iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        if nested {
            return format!("Table ({} rows: {})", self.0.height(), names);
        }
        let more = self.0.height().saturating_sub(SHOWN_ROWS);
        let rows = self.to_csv(SHOWN_ROWS);
        if more > 0 { format!("{}\n… {} more rows", rows, more) } else { rows }
    }

    pub(crate) fn series(&self) -> Vec<Series> {
        self.0.columns().iter().map(|c| c.as_materialized_series().clone()).collect()
    }

    /// Each row as a map from column to value, with `()` where one is missing.
    pub(crate) fn rows(&self) -> Vec<rhai::Map> {
        let columns = self.series();
        (0..self.0.height()).map(|row| {
                                columns.iter().map(|c| (c.name().as_str().into(), values::cell(c, row))).collect()
                            })
                            .collect()
    }

    /// Roughly how much memory it takes, for the budget saved results have.
    pub(crate) fn bytes(&self) -> usize {
        self.0.estimated_size()
    }
}

impl TableColumn {
    pub(crate) fn shown(&self, format: impl Fn(&rhai::Dynamic) -> String) -> String {
        const SHOWN: usize = 20;
        let mut parts: Vec<String> = (0..self.0.len().min(SHOWN)).map(|row| format(&values::cell(&self.0, row))).collect();
        if self.0.len() > SHOWN {
            parts.push(format!("… {} more", self.0.len() - SHOWN));
        }
        format!("[{}]", parts.join(", "))
    }

    pub(crate) fn bytes(&self) -> usize {
        self.0.estimated_size()
    }
}

/// Quotes a cell when it holds a comma, quote or line break (RFC 4180).
fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

// Between columns and the other built-in modules.
impl TableColumn {
    /// Every value, with NaN or blank text where one is missing.
    pub(crate) fn values_or_blanks(&self) -> Vec<rhai::Dynamic> {
        let blank = if values::kind(&self.0) == "numbers" { rhai::Dynamic::from_float(f64::NAN) } else { rhai::Dynamic::from("") };
        (0..self.0.len()).map(|row| values::cell(&self.0, row)).map(|v| if v.is_unit() { blank.clone() } else { v }).collect()
    }

    /// Its numbers, with gaps where they're missing.
    pub(crate) fn numbers(&self) -> Result<Vec<Option<f64>>, String> {
        values::Numbers::of(&self.0).map(values::Numbers::decimals).map_err(|e| message(*e))
    }

    /// Its numbers, when none are missing.
    pub(crate) fn complete_numbers(&self) -> Result<Vec<f64>, String> {
        let complete: Option<Vec<f64>> = self.numbers()?.into_iter().collect();
        complete.ok_or_else(|| format!("`{}` has missing values. Use `drop_missing()` or `fill_missing(0)` first.", self.0.name()))
    }

    /// A column of this name with other numbers.
    pub(crate) fn with_numbers(&self, numbers: Vec<Option<f64>>) -> TableColumn {
        TableColumn(values::decimals(self.0.name(), numbers.into_iter()))
    }
}

/// The words of an error made here, without the place Rhai adds.
pub(crate) fn message(error: rhai::EvalAltResult) -> String {
    match error {
        rhai::EvalAltResult::ErrorRuntime(message, _) => message.to_string(),
        other => other.to_string(),
    }
}

/// `la::from_table(t)` and `m.to_table(["a", "b"])`.
pub(super) fn matrix_functions(m: &mut rhai::Module) {
    use super::linear_algebra::Matrix;
    use rhai::{Array, FnNamespace, FuncRegistration};

    m.set_native_fn("from_table", |t: Table| {
         let columns = t.series().into_iter().map(|c| TableColumn(c).complete_numbers()).collect::<Result<Vec<_>, _>>().or_else(values::fail)?;
         Matrix::from_columns(columns).or_else(values::fail)
     });
    FuncRegistration::new("to_table").with_namespace(FnNamespace::Global).set_into_module(m, |a: &mut Matrix, names: Array| {
        if names.len() != a.0.ncols() {
            return values::fail(format!("`to_table` needs a name for each column: there are {} columns and {} names.", a.0.ncols(), names.len()));
        }
        let columns = names.iter().zip(a.0.column_iter()).map(|(name, column)| {
                                                              values::decimals(&name.to_string().into(), column.iter().map(|v| Some(*v)))
                                                          });
        let height = a.0.nrows();
        values::polars(DataFrame::new(height, columns.map(Column::from).collect())).map(Table)
    });
}
