//! A dataset for the host to show whole: a short preview, and a view that sorts, filters and pages
//! through every row.

use std::{cmp::Ordering, sync::Arc};

use parking_lot::Mutex;

use crate::ecosystem::datasets::dataset::{Dataset, DatasetColumn, DatasetError};

/// The first rows of a dataset, and how many it has in all.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct DatasetPreview {
    pub columns: Vec<DatasetColumn>,
    pub row_count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct DatasetSort {
    pub column: u32,
    pub ascending: bool,
}

/// Rows of a view, and how many rows match its filter in all.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct DatasetPage {
    pub rows: Vec<Vec<String>>,
    pub matching_count: u64,
}

fn delimiter_byte(delimiter: &str) -> u8 {
    match delimiter.as_bytes() {
        [byte] => *byte,
        _ => b',',
    }
}

/// Reads the first `rows` rows of a dataset, read the same way notes read it, and counts every
/// row (reading only the first column for the count).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn preview_dataset(bytes: Vec<u8>, delimiter: String, has_header: bool, rows: u32) -> Result<DatasetPreview, DatasetError> {
    use polars::prelude::{CsvEncoding, CsvReadOptions, SerReader};

    let separator = delimiter_byte(&delimiter);
    let preview = Dataset::from_bytes("preview", &bytes, separator, has_header, Some(rows as usize))?;
    let counted = CsvReadOptions::default().with_has_header(has_header)
                                           .with_infer_schema_length(Some(0))
                                           .with_projection(Some(Arc::new(vec![0])))
                                           .map_parse_options(|o| {
                                               o.with_separator(separator)
                                                .with_encoding(CsvEncoding::LossyUtf8)
                                                .with_truncate_ragged_lines(true)
                                           })
                                           .into_reader_with_file_handle(std::io::Cursor::new(bytes.as_slice()))
                                           .finish()
                                           .map_err(|e| DatasetError::InvalidCsv(e.to_string()))?;
    Ok(DatasetPreview { columns: preview.columns,
                        row_count: counted.height() as u64 })
}

/// A whole dataset, for a host's table viewer: sorts by a column (numerically for numeric
/// columns, empty cells last either way), filters rows by text in any cell, and pages through
/// the result. It holds the dataset until the host drops it.
#[cfg_attr(feature = "uniffi", derive(uniffi::Object))]
pub struct DatasetView {
    dataset: Dataset,
    numeric: Vec<bool>,
    /// The order of rows for the last sort and filter asked for, so paging doesn't redo it.
    last: Mutex<Option<(Option<DatasetSort>, Option<String>, Arc<Vec<usize>>)>>,
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl DatasetView {
    #[cfg_attr(feature = "uniffi", uniffi::constructor)]
    pub fn new(bytes: Vec<u8>, delimiter: String, has_header: bool) -> Result<Arc<DatasetView>, DatasetError> {
        let dataset = Dataset::from_bytes("view", &bytes, delimiter_byte(&delimiter), has_header, None)?;
        let numeric = dataset.columns.iter().map(|c| c.is_numeric()).collect();
        Ok(Arc::new(DatasetView { dataset,
                                  numeric,
                                  last: Mutex::new(None) }))
    }

    pub fn column_names(&self) -> Vec<String> {
        self.dataset.column_names()
    }

    pub fn numeric_columns(&self) -> Vec<bool> {
        self.numeric.clone()
    }

    pub fn page(&self, offset: u64, limit: u32, sort: Option<DatasetSort>, filter: Option<String>) -> DatasetPage {
        let filter = filter.map(|f| f.trim().to_lowercase()).filter(|f| !f.is_empty());
        let order = self.order(sort, filter);
        let start = (offset as usize).min(order.len());
        let end = start.saturating_add(limit as usize).min(order.len());
        let rows = order[start..end].iter().map(|&row| self.row(row)).collect();
        DatasetPage { rows,
                      matching_count: order.len() as u64 }
    }
}

impl DatasetView {
    fn row(&self, row: usize) -> Vec<String> {
        self.dataset.columns.iter().map(|c| c.values.get(row).cloned().unwrap_or_default()).collect()
    }

    fn order(&self, sort: Option<DatasetSort>, filter: Option<String>) -> Arc<Vec<usize>> {
        let mut last = self.last.lock();
        if let Some((s, f, order)) = last.as_ref() {
            if *s == sort && *f == filter {
                return order.clone();
            }
        }
        let columns = &self.dataset.columns;
        let mut order: Vec<usize> = (0..self.dataset.row_count())
            .filter(|&row| match &filter {
                Some(text) => columns.iter().any(|c| c.values.get(row).is_some_and(|v| v.to_lowercase().contains(text))),
                None => true,
            })
            .collect();
        if let Some(sort) = sort.filter(|s| (s.column as usize) < columns.len()) {
            let column = &columns[sort.column as usize];
            let numeric = self.numeric[sort.column as usize];
            order.sort_by(|&a, &b| {
                let (x, y) = (column.values[a].trim(), column.values[b].trim());
                match (x.is_empty(), y.is_empty()) {
                    (true, true) => return Ordering::Equal,
                    (true, false) => return Ordering::Greater,
                    (false, true) => return Ordering::Less,
                    _ => {}
                }
                let ordering = if numeric {
                    match (x.parse::<f64>(), y.parse::<f64>()) {
                        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                        (Ok(_), Err(_)) => Ordering::Less,
                        (Err(_), Ok(_)) => Ordering::Greater,
                        _ => x.to_lowercase().cmp(&y.to_lowercase()),
                    }
                } else {
                    x.to_lowercase().cmp(&y.to_lowercase())
                };
                if sort.ascending { ordering } else { ordering.reverse() }
            });
        }
        let order = Arc::new(order);
        *last = Some((sort, filter, order.clone()));
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered(rows: usize) -> Vec<u8> {
        let mut csv = String::from("label,value\n");
        for i in 0..rows {
            csv.push_str(&format!("row-{},{}\n", i, i));
        }
        csv.into_bytes()
    }

    fn view(csv: &str) -> Arc<DatasetView> {
        DatasetView::new(csv.as_bytes().to_vec(), ",".to_string(), true).expect("Reads")
    }

    #[test]
    fn preview_counts_all_rows() {
        let preview = preview_dataset(numbered(1000), ",".to_string(), true, 8).unwrap();
        assert_eq!(preview.columns.len(), 2);
        assert_eq!(preview.columns[0].values.len(), 8);
        assert_eq!(preview.row_count, 1000);
    }

    #[test]
    fn preview_with_no_rows_still_names_columns() {
        let preview = preview_dataset(numbered(3), ",".to_string(), true, 0).unwrap();
        assert_eq!(preview.columns.iter().map(|c| c.name.clone()).collect::<Vec<_>>(), vec!["label", "value"]);
        assert_eq!(preview.row_count, 3);
    }

    #[test]
    fn sorts_numbers_numerically() {
        let v = view("n\n10\n9\n\n100\n");
        let column = |page: DatasetPage| page.rows.into_iter().map(|r| r[0].clone()).collect::<Vec<_>>();
        let up = v.page(0, 10, Some(DatasetSort { column: 0, ascending: true }), None);
        assert_eq!(column(up), vec!["9", "10", "100", ""]);
        let down = v.page(0, 10, Some(DatasetSort { column: 0, ascending: false }), None);
        assert_eq!(column(down), vec!["100", "10", "9", ""]);
    }

    #[test]
    fn sorts_text_ignoring_case() {
        let v = view("name\nbeta\nAlpha\ngamma\n");
        let page = v.page(0, 10, Some(DatasetSort { column: 0, ascending: true }), None);
        assert_eq!(page.rows.into_iter().map(|r| r[0].clone()).collect::<Vec<_>>(), vec!["Alpha", "beta", "gamma"]);
    }

    #[test]
    fn filters_any_column() {
        let v = view("a,b\nxABy,1\nno,2\nzz,cab\n");
        let page = v.page(0, 10, None, Some("ab".to_string()));
        assert_eq!(page.matching_count, 2);
        assert_eq!(page.rows.len(), 2);
    }

    #[test]
    fn pages_through_rows() {
        let v = DatasetView::new(numbered(450), ",".to_string(), true).unwrap();
        let page = v.page(400, 200, None, None);
        assert_eq!(page.rows.len(), 50);
        assert_eq!(page.matching_count, 450);
        assert_eq!(page.rows[0], vec!["row-400", "400"]);
        assert!(v.page(500, 200, None, None).rows.is_empty());
    }

    #[test]
    fn describes_columns() {
        let v = view("name,value\na,1\nb,2\n");
        assert_eq!(v.column_names(), vec!["name", "value"]);
        assert_eq!(v.numeric_columns(), vec![false, true]);
    }

    #[test]
    fn view_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<DatasetView>();
    }
}
