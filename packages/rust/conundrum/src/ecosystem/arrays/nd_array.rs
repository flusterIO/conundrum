//! An n-dimensional array of numbers, cheap to copy: copies and slices share their values.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, OnceLock},
};

use nalgebra::Complex;
use ndarray::{ArcArray, IxDyn};

/// The most values an array can have in a note, or as the result of a calculation (256 MB).
pub const MAX_VALUES: usize = 32_000_000;

pub type RealValues = ArcArray<f64, IxDyn>;
pub type ComplexValues = ArcArray<Complex<f64>, IxDyn>;

/// Every type of number is worked with in 64 bits. The host's file keeps its own type.
#[derive(Clone)]
pub enum Values {
    Real(RealValues),
    Complex(ComplexValues),
}

#[derive(Clone)]
pub struct NdArray {
    values: Values,
    /// Its values are the ones the array cache holds, so they're counted there.
    from_library: bool,
    fingerprint: Arc<OnceLock<u64>>,
}

impl NdArray {
    pub fn new(values: Values) -> Result<NdArray, String> {
        let array = NdArray { values,
                              from_library: false,
                              fingerprint: Arc::default() };
        check_size(array.shape())?;
        Ok(array)
    }

    /// The same array, marked as one the array cache holds.
    pub fn in_library(self) -> NdArray {
        NdArray { from_library: true,
                  ..self }
    }

    /// An array that shares this one's memory, such as a slice of it.
    pub fn sharing(&self, values: Values) -> NdArray {
        NdArray { values,
                  from_library: self.from_library,
                  fingerprint: Arc::default() }
    }

    pub fn values(&self) -> &Values {
        &self.values
    }

    pub fn shape(&self) -> &[usize] {
        match &self.values {
            Values::Real(v) => v.shape(),
            Values::Complex(v) => v.shape(),
        }
    }

    pub fn len(&self) -> usize {
        match &self.values {
            Values::Real(v) => v.len(),
            Values::Complex(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The values, when they're ordinary numbers.
    pub fn real(&self) -> Result<&RealValues, String> {
        match &self.values {
            Values::Real(v) => Ok(v),
            Values::Complex(_) => {
                Err("This array holds complex numbers. Use `.real()` or `.abs()` to get ordinary ones.".to_string())
            }
        }
    }

    /// The values of an array with one dimension.
    pub fn list(&self) -> Result<Vec<f64>, String> {
        let values = self.real()?;
        match self.shape().len() {
            1 => Ok(values.iter().copied().collect()),
            _ => Err(format!("This needs a list of numbers, not a {self}. Pick a row or column, or add `.flatten()`.")),
        }
    }

    /// Changes whenever the shape or any value does. Worked out once.
    pub fn fingerprint(&self) -> u64 {
        *self.fingerprint.get_or_init(|| {
                             let mut hasher = DefaultHasher::new();
                             self.shape().hash(&mut hasher);
                             match &self.values {
                                 Values::Real(v) => v.iter().for_each(|x| x.to_bits().hash(&mut hasher)),
                                 Values::Complex(v) => {
                                     v.iter().for_each(|x| (x.re.to_bits(), x.im.to_bits()).hash(&mut hasher))
                                 }
                             }
                             hasher.finish()
                         })
    }

    /// How much memory its values take.
    pub fn memory(&self) -> usize {
        match &self.values {
            Values::Real(v) => v.len() * 8,
            Values::Complex(v) => v.len() * 16,
        }
    }

    /// Roughly how much memory it takes beyond what the array cache already counts.
    pub fn bytes(&self) -> usize {
        64 + if self.from_library { 0 } else { self.memory() }
    }
}

/// Without its values, which can be millions.
impl std::fmt::Debug for NdArray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NdArray({self})")
    }
}

impl std::fmt::Display for NdArray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} array", shown_shape(self.shape()))
    }
}

/// How many values a shape holds, or `None` if that's too many to count.
pub fn count(shape: &[usize]) -> Option<usize> {
    let extent = extent(shape)?;
    Some(if shape.contains(&0) { 0 } else { extent })
}

/// Its sides multiplied, leaving out the empty ones. An array without values can still have a side of
/// a trillion, and working along that side would take as long as if it had them.
pub fn extent(shape: &[usize]) -> Option<usize> {
    shape.iter()
         .filter(|side| **side > 0)
         .try_fold(1usize, |total, side| total.checked_mul(*side))
         .filter(|extent| isize::try_from(*extent).is_ok())
}

/// Refuses a shape with more values than a note can use.
pub fn check_size(shape: &[usize]) -> Result<(), String> {
    match extent(shape) {
        Some(n) if n <= MAX_VALUES => Ok(()),
        _ => Err(format!("A {} array is too large to use in a note, which can take 32 million values. Save a smaller part of it.",
                         shown_shape(shape))),
    }
}

/// A shape as people write it: `2×3×4`.
pub fn shown_shape(shape: &[usize]) -> String {
    match shape {
        [] => "0-dimensional".to_string(),
        [n] => format!("{n}-value"),
        _ => shape.iter().map(usize::to_string).collect::<Vec<_>>().join("×"),
    }
}
