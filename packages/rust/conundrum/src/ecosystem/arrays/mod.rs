//! N-dimensional arrays that notes load by name: `array("heat-grid")` in a plot or a `<Logic>` block.
//!
//! The host keeps each array as a NumPy `.npy` file. Conundrum reads it into an
//! [`nd_array::NdArray`], which plots draw and Logic calculates with.
pub mod nd_array;
pub mod npy;
