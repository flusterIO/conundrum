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
        let mut reader = csv::ReaderBuilder::new().delimiter(delimiter)
                                                  .flexible(true)
                                                  .trim(csv::Trim::All)
                                                  .from_reader(text.as_bytes());
        let headers = reader.headers().map_err(|e| DatasetError::InvalidCsv(e.to_string()))?.clone();
        if headers.is_empty() {
            return Err(DatasetError::MissingHeader);
        }
        let mut columns: Vec<DatasetColumn> = headers.iter()
                                                     .map(|h| DatasetColumn { name: h.to_string(),
                                                                              values: Vec::new() })
                                                     .collect();
        for record in reader.records() {
            let record = record.map_err(|e| DatasetError::InvalidCsv(e.to_string()))?;
            for (i, column) in columns.iter_mut().enumerate() {
                column.values.push(record.get(i).unwrap_or("").to_string());
            }
        }
        Ok(Dataset { name: name.to_string(),
                     columns })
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
}
