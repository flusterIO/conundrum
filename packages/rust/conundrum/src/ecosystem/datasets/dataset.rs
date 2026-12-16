use serde::{Deserialize, Serialize};
use thiserror::Error;
use typeshare::typeshare;

/// A table of data, by column. Cells are kept as written; numeric columns are read with
/// [`DatasetColumn::numbers`].
#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct Dataset {
    /// The name notes use to refer to it, e.g. `data="experiment_1"`.
    pub name: String,
    pub columns: Vec<DatasetColumn>,
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct DatasetColumn {
    /// The column's header.
    pub name: String,
    /// The column's cells, as written.
    pub values: Vec<String>,
}

#[derive(Debug, Error, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum DatasetError {
    #[error("Couldn't read the data as CSV: {0}")]
    InvalidCsv(String),
    #[error("The data has no header row.")]
    MissingHeader,
    #[error("The data has no rows.")]
    Empty,
}

impl DatasetColumn {
    /// The cells as numbers. Cells that aren't numbers (blank, `NA`, text) are NaN, so a plot
    /// leaves a gap there.
    pub fn numbers(&self) -> Vec<f64> {
        self.values.iter().map(|v| v.trim().parse::<f64>().unwrap_or(f64::NAN)).collect()
    }

    /// Whether most cells are numbers, i.e. this column can be plotted on a numeric axis.
    pub fn is_numeric(&self) -> bool {
        let filled: Vec<&String> = self.values.iter().filter(|v| !v.trim().is_empty()).collect();
        !filled.is_empty() && filled.iter().filter(|v| v.trim().parse::<f64>().is_ok()).count() * 2 > filled.len()
    }
}

impl Dataset {
    /// Reads a CSV (or, with `delimiter = b'\t'`, TSV) with a header row.
    pub fn from_delimited(name: &str, text: &str, delimiter: u8) -> Result<Dataset, DatasetError> {
        Self::from_bytes(name, text.as_bytes(), delimiter, true, None)
    }

    /// Reads delimited text. Every column is read as text, so a column mixing numbers and words
    /// never fails; headers and cells are trimmed, and missing cells are empty. Without a header
    /// row the columns are named `Column 1`, `Column 2`, …. `max_rows` stops reading early.
    /// Bytes that aren't UTF-8 are replaced rather than refused.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_bytes(name: &str,
                      bytes: &[u8],
                      delimiter: u8,
                      has_header: bool,
                      max_rows: Option<usize>)
                      -> Result<Dataset, DatasetError> {
        use polars::prelude::{CsvEncoding, CsvReadOptions, SerReader};

        if bytes.iter().all(|b| b.is_ascii_whitespace()) {
            return Err(DatasetError::Empty);
        }
        let frame = CsvReadOptions::default().with_has_header(has_header)
                                             .with_infer_schema_length(Some(0))
                                             .with_n_rows(max_rows)
                                             .map_parse_options(|o| {
                                                 o.with_separator(delimiter)
                                                  .with_encoding(CsvEncoding::LossyUtf8)
                                                  .with_truncate_ragged_lines(true)
                                             })
                                             .into_reader_with_file_handle(std::io::Cursor::new(bytes))
                                             .finish()
                                             .map_err(|e| DatasetError::InvalidCsv(e.to_string()))?;
        let mut columns = Vec::with_capacity(frame.width());
        for (i, column) in frame.columns().iter().enumerate() {
            let name = if has_header {
                column.name().trim().to_string()
            } else {
                format!("Column {}", i + 1)
            };
            let text = column.str().map_err(|e| DatasetError::InvalidCsv(e.to_string()))?;
            let values = text.iter().map(|v| v.map(|v| v.trim().to_string()).unwrap_or_default()).collect();
            columns.push(DatasetColumn { name, values });
        }
        if columns.is_empty() {
            return Err(DatasetError::MissingHeader);
        }
        Ok(Dataset { name: name.to_string(),
                     columns })
    }

    /// The wasm build has no Polars; it reads with the `csv` crate.
    #[cfg(target_arch = "wasm32")]
    pub fn from_bytes(name: &str,
                      bytes: &[u8],
                      delimiter: u8,
                      has_header: bool,
                      max_rows: Option<usize>)
                      -> Result<Dataset, DatasetError> {
        if bytes.iter().all(|b| b.is_ascii_whitespace()) {
            return Err(DatasetError::Empty);
        }
        let text = String::from_utf8_lossy(bytes);
        let mut reader = csv::ReaderBuilder::new().delimiter(delimiter)
                                                  .has_headers(has_header)
                                                  .flexible(true)
                                                  .trim(csv::Trim::All)
                                                  .from_reader(text.as_bytes());
        let mut columns: Vec<DatasetColumn> = if has_header {
            let headers = reader.headers().map_err(|e| DatasetError::InvalidCsv(e.to_string()))?.clone();
            if headers.is_empty() {
                return Err(DatasetError::MissingHeader);
            }
            headers.iter()
                   .map(|h| DatasetColumn { name: h.to_string(),
                                            values: Vec::new() })
                   .collect()
        } else {
            Vec::new()
        };
        for (row, record) in reader.records().enumerate() {
            if max_rows.is_some_and(|max| row >= max) {
                break;
            }
            let record = record.map_err(|e| DatasetError::InvalidCsv(e.to_string()))?;
            while columns.len() < record.len() {
                let n = columns.len() + 1;
                columns.push(DatasetColumn { name: format!("Column {}", n),
                                             values: vec![String::new(); row] });
            }
            for (i, column) in columns.iter_mut().enumerate() {
                column.values.push(record.get(i).unwrap_or("").to_string());
            }
        }
        Ok(Dataset { name: name.to_string(),
                     columns })
    }

    /// Roughly how much memory the dataset takes, for the cache's budget.
    pub fn estimated_bytes(&self) -> usize {
        const STRING_OVERHEAD: usize = 24;
        self.name.len()
        + self.columns
              .iter()
              .map(|c| {
                  c.name.len() + STRING_OVERHEAD + c.values.iter().map(|v| v.len() + STRING_OVERHEAD).sum::<usize>()
              })
              .sum::<usize>()
    }

    pub fn from_csv(name: &str, text: &str) -> Result<Dataset, DatasetError> {
        Self::from_delimited(name, text, b',')
    }

    /// A column by its header, ignoring case and surrounding spaces.
    pub fn column(&self, name: &str) -> Option<&DatasetColumn> {
        let name = name.trim();
        self.columns.iter().find(|c| c.name.trim().eq_ignore_ascii_case(name))
    }

    pub fn column_names(&self) -> Vec<String> {
        self.columns.iter().map(|c| c.name.clone()).collect()
    }

    pub fn row_count(&self) -> usize {
        self.columns.first().map(|c| c.values.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_csv_columns() {
        let data = Dataset::from_csv("run", "time, voltage,label\n0, 1.5,a\n1,NA,b\n").unwrap();
        assert_eq!(data.column_names(), vec!["time", "voltage", "label"]);
        assert_eq!(data.column("Voltage").unwrap().numbers()[0], 1.5);
        assert!(data.column("voltage").unwrap().numbers()[1].is_nan());
        assert!(data.column("time").unwrap().is_numeric());
        assert!(!data.column("label").unwrap().is_numeric());
        assert_eq!(data.row_count(), 2);
    }

    fn csv(bytes: &[u8]) -> Dataset {
        Dataset::from_bytes("t", bytes, b',', true, None).expect("Reads")
    }

    #[test]
    fn quoted_cells_keep_commas_and_newlines() {
        let data = csv(b"a,b\n\"x, y\",\"line1\nline2\"\n");
        assert_eq!(data.column("a").unwrap().values, vec!["x, y"]);
        assert_eq!(data.column("b").unwrap().values, vec!["line1\nline2"]);
    }

    #[test]
    fn blank_and_na_cells_are_kept_as_written() {
        let data = csv(b"t,v\n0,\n1,NA\n");
        assert_eq!(data.column("v").unwrap().values, vec!["", "NA"]);
        assert!(data.column("v").unwrap().numbers()[0].is_nan());
    }

    #[test]
    fn ragged_rows_are_padded() {
        let data = csv(b"a,b,c\n1,2\n");
        assert_eq!(data.column("c").unwrap().values, vec![""]);
    }

    #[test]
    fn reads_tsv() {
        let data = Dataset::from_bytes("t", b"a\tb\n1\t2\n", b'\t', true, None).unwrap();
        assert_eq!(data.column("b").unwrap().values, vec!["2"]);
    }

    #[test]
    fn no_header_names_columns() {
        let data = Dataset::from_bytes("t", b"1,2\n3,4\n", b',', false, None).unwrap();
        assert_eq!(data.column_names(), vec!["Column 1", "Column 2"]);
        assert_eq!(data.row_count(), 2);
    }

    #[test]
    fn max_rows_stops_early() {
        let mut text = String::from("n,sq\n");
        for i in 0..1000 {
            text.push_str(&format!("{},{}\n", i, i * i));
        }
        let data = Dataset::from_bytes("t", text.as_bytes(), b',', true, Some(8)).unwrap();
        assert_eq!(data.row_count(), 8);
    }

    #[test]
    fn empty_and_header_only_files() {
        assert!(matches!(Dataset::from_bytes("t", b"", b',', true, None),
                         Err(DatasetError::Empty) | Err(DatasetError::MissingHeader)));
        let header_only = csv(b"a,b\n");
        assert_eq!(header_only.row_count(), 0);
        assert_eq!(header_only.column_names(), vec!["a", "b"]);
    }

    #[test]
    fn reads_latin1_lossily() {
        let data = csv(b"name\ncaf\xe9\n");
        assert!(data.column("name").unwrap().values[0].starts_with("caf"));
    }

    #[test]
    fn estimated_bytes_grows_with_data() {
        let small = csv(b"a\n1\n");
        let large = csv(b"a\n1\n2\n3\n4\n");
        assert!(large.estimated_bytes() > small.estimated_bytes());
    }
}
