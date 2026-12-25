//! What the host shows about an array: its type, its shape and a corner of it.

use crate::ecosystem::arrays::{
    array_registry::{ArrayError, unreadable},
    npy::read_corner,
};

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ArraySummary {
    /// NumPy's name for the type of number, such as `float32`.
    pub dtype: String,
    pub shape: Vec<u64>,
    /// The corner of its first rows and columns, as text. The first two-dimensional slice when it
    /// has more dimensions, and one row when it has fewer.
    pub rows: Vec<Vec<String>>,
}

/// Checks a `.npy` file and describes it, reading only the values it shows.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn inspect_array(bytes: Vec<u8>, rows: u32, columns: u32) -> Result<ArraySummary, ArrayError> {
    let (header, rows) = read_corner(&bytes, rows as usize, columns as usize).map_err(unreadable)?;
    Ok(ArraySummary { dtype: header.dtype,
                      shape: header.shape.iter().map(|side| *side as u64).collect(),
                      rows })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecosystem::arrays::npy::tests::fixture;

    fn inspect(name: &str) -> ArraySummary {
        inspect_array(fixture(name), 2, 2).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    #[test]
    fn inspects_a_corner() {
        let cube = inspect("cube");
        assert_eq!((cube.dtype.as_str(), cube.shape), ("int64", vec![2, 3, 4]));
        assert_eq!(cube.rows, [["0", "1"], ["4", "5"]]);
        assert_eq!(inspect("fortran").rows, [["1", "2"], ["4", "5"]]);
        assert_eq!(inspect("big_endian").rows, [["1", "2"], ["4", "5"]]);
        assert_eq!(inspect("bool").rows, [["false", "true"], ["true", "true"]]);
        assert_eq!(inspect("complex64").rows, [["0 + 0i", "1 + 0i"], ["3 + 0i", "4 + 0i"]]);
    }

    #[test]
    fn inspects_scalars_and_empty_arrays() {
        assert_eq!(inspect("scalar").rows, [["7.5"]]);
        let empty = inspect("empty");
        assert_eq!((empty.shape, empty.rows), (vec![0, 3], Vec::<Vec<String>>::new()));
        assert_eq!(inspect("special").rows, [["NaN", "∞"]]);
    }

    #[test]
    fn damaged_files_say_so() {
        let ArrayError::Unreadable { message } = inspect_array(b"nope".to_vec(), 2, 2).unwrap_err();
        assert!(message.contains("NumPy"), "{message}");
    }
}
