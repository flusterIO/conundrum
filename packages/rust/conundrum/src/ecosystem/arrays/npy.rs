//! Reads NumPy's `.npy` files: a short text header, then the raw values.
//! See <https://numpy.org/doc/stable/reference/generated/numpy.lib.format.html>.

use nalgebra::Complex;
use ndarray::{Array, IxDyn, ShapeBuilder};

use crate::{
    ecosystem::arrays::nd_array::{NdArray, Values, check_size, count},
    parsers::conundrum::rhai::rhai_value_format::format_float,
};

const MAGIC: &[u8] = b"\x93NUMPY";
/// NumPy's own limit.
const MAX_DIMENSIONS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Bool,
    Int,
    Uint,
    Float,
    Complex,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NpyHeader {
    /// NumPy's name for the type of number, such as `float32`.
    pub dtype: String,
    pub shape: Vec<usize>,
    pub fortran: bool,
    kind: Kind,
    /// Bytes in one value.
    size: usize,
    big_endian: bool,
    /// Where the values start.
    offset: usize,
}

fn damaged(what: &str) -> String {
    format!("This isn't a NumPy array file, or it's damaged: {what}.")
}

/// What follows `'key':` in the header, which is a Python dictionary.
fn entry<'a>(header: &'a str, key: &str) -> Result<&'a str, String> {
    let missing = || damaged(&format!("its header has no `{key}`"));
    let start = header.find(&format!("'{key}'")).ok_or_else(missing)? + key.len() + 2;
    Ok(header[start..].trim_start().strip_prefix(':').ok_or_else(missing)?.trim_start())
}

/// The kind, size and byte order in a type such as `<f8`.
fn number_type(entry: &str) -> Result<(Kind, usize, bool), String> {
    let unusable = |name: &str| format!("Fluster arrays hold numbers, and this file holds something else ({name}).");
    let Some(descr) = entry.strip_prefix('\'').and_then(|rest| rest.split('\'').next()) else {
        return Err(unusable("a table with named columns"));
    };
    let (order, name) = match descr.chars().next() {
        Some(c @ ('<' | '>' | '|' | '=')) => (c, &descr[1..]),
        _ => ('=', descr),
    };
    let (kind, size) = match name {
        "b1" => (Kind::Bool, 1),
        "i1" => (Kind::Int, 1),
        "i2" => (Kind::Int, 2),
        "i4" => (Kind::Int, 4),
        "i8" => (Kind::Int, 8),
        "u1" => (Kind::Uint, 1),
        "u2" => (Kind::Uint, 2),
        "u4" => (Kind::Uint, 4),
        "u8" => (Kind::Uint, 8),
        "f2" => (Kind::Float, 2),
        "f4" => (Kind::Float, 4),
        "f8" => (Kind::Float, 8),
        "c8" => (Kind::Complex, 8),
        "c16" => (Kind::Complex, 16),
        _ => return Err(unusable(&format!("type `{descr}`"))),
    };
    Ok((kind, size, order == '>'))
}

fn shape_of(entry: &str) -> Result<Vec<usize>, String> {
    let sides = entry.strip_prefix('(')
                     .and_then(|rest| rest.split_once(')'))
                     .ok_or_else(|| damaged("its shape can't be read"))?
                     .0;
    let shape = sides.split(',')
                     .map(str::trim)
                     .filter(|side| !side.is_empty())
                     .map(|side| side.parse::<usize>().map_err(|_| damaged("its shape can't be read")))
                     .collect::<Result<Vec<_>, _>>()?;
    if shape.len() > MAX_DIMENSIONS {
        return Err(damaged("it has more than 64 dimensions"));
    }
    Ok(shape)
}

/// Reads the header, and checks that the file has all the values it promises.
pub fn read_header(bytes: &[u8]) -> Result<NpyHeader, String> {
    if !bytes.starts_with(MAGIC) {
        return Err(damaged("it doesn't start the way one does"));
    }
    let cut_short = || damaged("it's cut short");
    let version = *bytes.get(6).ok_or_else(cut_short)?;
    let (length, start) = match version {
        1 => (u16::from_le_bytes(first(bytes.get(8..10).ok_or_else(cut_short)?)) as usize, 10),
        2 | 3 => (u32::from_le_bytes(first(bytes.get(8..12).ok_or_else(cut_short)?)) as usize, 12),
        _ => return Err(format!("This file uses version {version} of NumPy's format, which Fluster can't read yet.")),
    };
    let offset = start + length;
    let header = std::str::from_utf8(bytes.get(start..offset).ok_or_else(cut_short)?)
        .map_err(|_| damaged("its header isn't text"))?;
    let (kind, size, big_endian) = number_type(entry(header, "descr")?)?;
    let shape = shape_of(entry(header, "shape")?)?;
    let needed = count(&shape).and_then(|n| n.checked_mul(size));
    if needed.is_none_or(|needed| bytes.len() - offset < needed) {
        return Err(cut_short());
    }
    let name = match kind {
        Kind::Bool => "bool".to_string(),
        Kind::Int => format!("int{}", size * 8),
        Kind::Uint => format!("uint{}", size * 8),
        Kind::Float => format!("float{}", size * 8),
        Kind::Complex => format!("complex{}", size * 8),
    };
    Ok(NpyHeader { dtype: name,
                   shape,
                   fortran: entry(header, "fortran_order")?.starts_with("True"),
                   kind,
                   size,
                   big_endian,
                   offset })
}

/// The first `N` bytes, which the caller has checked are there.
fn first<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&bytes[..N]);
    out
}

/// A 16-bit float, which Rust has no type for yet.
fn half(bits: u16) -> f64 {
    let sign = if bits >> 15 == 1 { -1.0 } else { 1.0 };
    let (exponent, fraction) = (((bits >> 10) & 0x1f) as i32, (bits & 0x3ff) as f64);
    match exponent {
        0 => sign * fraction * 2f64.powi(-24),
        31 if fraction == 0.0 => sign * f64::INFINITY,
        31 => f64::NAN,
        _ => sign * (1.0 + fraction / 1024.0) * 2f64.powi(exponent - 15),
    }
}

/// Every value in `data`, in the order they're stored.
fn numbers(data: &[u8], kind: Kind, size: usize, big_endian: bool) -> Vec<f64> {
    macro_rules! read {
        ($type:ty, $convert:expr) => {
            data.chunks_exact(size)
                .map(|value| {
                    let value = first(value);
                    $convert(if big_endian { <$type>::from_be_bytes(value) } else { <$type>::from_le_bytes(value) })
                })
                .collect()
        };
    }
    match (kind, size) {
        (Kind::Bool, _) => data.iter().map(|byte| f64::from(u8::from(*byte != 0))).collect(),
        (Kind::Int, 1) => read!(i8, f64::from),
        (Kind::Int, 2) => read!(i16, f64::from),
        (Kind::Int, 4) => read!(i32, f64::from),
        (Kind::Int, _) => read!(i64, |n| n as f64),
        (Kind::Uint, 1) => read!(u8, f64::from),
        (Kind::Uint, 2) => read!(u16, f64::from),
        (Kind::Uint, 4) => read!(u32, f64::from),
        (Kind::Uint, _) => read!(u64, |n| n as f64),
        (_, 2) => read!(u16, half),
        (_, 4) => read!(f32, f64::from),
        _ => read!(f64, |n| n),
    }
}

/// Reads a whole file, unless it has more values than a note can use.
pub fn read_npy(bytes: &[u8]) -> Result<NdArray, String> {
    let header = read_header(bytes)?;
    check_size(&header.shape)?;
    let total = count(&header.shape).unwrap_or(0);
    let data = &bytes[header.offset..header.offset + total * header.size];
    let values = if header.kind == Kind::Complex {
        let parts = numbers(data, Kind::Float, header.size / 2, header.big_endian);
        let pairs = parts.chunks_exact(2).map(|pair| Complex::new(pair[0], pair[1])).collect();
        Values::Complex(shaped(&header, pairs)?)
    } else {
        Values::Real(shaped(&header, numbers(data, header.kind, header.size, header.big_endian))?)
    };
    NdArray::new(values)
}

/// One value as text, exactly: whole numbers aren't rounded.
fn shown(value: &[u8], header: &NpyHeader) -> String {
    let float = |bytes: &[u8], size: usize| {
        let number = numbers(bytes, Kind::Float, size, header.big_endian)[0];
        // 0.1 in 32 bits is 0.1, not 0.1000000015.
        let short = if size == 4 { (number as f32).to_string().parse().unwrap_or(number) } else { number };
        format_float(short)
    };
    macro_rules! whole {
        ($type:ty) => {
            if header.big_endian { <$type>::from_be_bytes(first(value)) } else { <$type>::from_le_bytes(first(value)) }.to_string()
        };
    }
    match (header.kind, header.size) {
        (Kind::Bool, _) => (value[0] != 0).to_string(),
        (Kind::Int, 1) => whole!(i8),
        (Kind::Int, 2) => whole!(i16),
        (Kind::Int, 4) => whole!(i32),
        (Kind::Int, _) => whole!(i64),
        (Kind::Uint, 1) => whole!(u8),
        (Kind::Uint, 2) => whole!(u16),
        (Kind::Uint, 4) => whole!(u32),
        (Kind::Uint, _) => whole!(u64),
        (Kind::Float, size) => float(value, size),
        (Kind::Complex, size) => {
            let (real, imaginary) = value.split_at(size / 2);
            let imaginary = float(imaginary, size / 2);
            match imaginary.strip_prefix('-') {
                Some(size_only) => format!("{} - {}i", float(real, size / 2), size_only),
                None => format!("{} + {}i", float(real, size / 2), imaginary),
            }
        }
    }
}

/// The header, and the corner of the file's first two-dimensional slice as text.
pub fn read_corner(bytes: &[u8], rows: usize, columns: usize) -> Result<(NpyHeader, Vec<Vec<String>>), String> {
    let header = read_header(bytes)?;
    if count(&header.shape) == Some(0) {
        return Ok((header, Vec::new()));
    }
    let sides = header.shape.len();
    let side = |from_end: usize| if sides >= from_end { header.shape[sides - from_end] } else { 1 };
    // How far apart, in values, neighbors along an axis are.
    let step = |from_end: usize| -> usize {
        if sides < from_end {
            0
        } else if header.fortran {
            header.shape[..sides - from_end].iter().product()
        } else {
            header.shape[sides - from_end + 1..].iter().product()
        }
    };
    let (down, across) = (step(2), step(1));
    let corner = (0..side(2).min(rows)).map(|row| {
                                           (0..side(1).min(columns)).map(|column| {
                                                                        let at = header.offset + (row * down + column * across) * header.size;
                                                                        shown(&bytes[at..at + header.size], &header)
                                                                    })
                                                                    .collect()
                                       })
                                       .collect();
    Ok((header, corner))
}

/// The values in the file's shape, stored row by row whichever way the file has them.
fn shaped<T: Clone>(header: &NpyHeader, values: Vec<T>) -> Result<ndarray::ArcArray<T, IxDyn>, String> {
    let shape = IxDyn(&header.shape).set_f(header.fortran);
    let array = Array::from_shape_vec(shape, values).map_err(|e| damaged(&e.to_string()))?;
    Ok(if header.fortran { array.as_standard_layout().into_owned() } else { array }.into_shared())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::ecosystem::arrays::nd_array::Values;

    pub(crate) fn fixture(name: &str) -> Vec<u8> {
        let path = format!("{}/tests/fixtures/npy/{}.npy", env!("CARGO_MANIFEST_DIR"), name);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn real(name: &str) -> (Vec<usize>, Vec<f64>) {
        let array = read_npy(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        (array.shape().to_vec(), array.real().unwrap().iter().copied().collect())
    }

    #[test]
    fn reads_every_type() {
        for name in ["int8", "int16", "int32", "int64", "uint8", "uint16", "uint32", "uint64", "float16", "float32", "float64"] {
            assert_eq!(read_header(&fixture(name)).unwrap().dtype, name);
            assert_eq!(real(name), (vec![2, 3], vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), "{name}");
        }
        assert_eq!(real("bool"), (vec![2, 3], vec![0.0, 1.0, 1.0, 1.0, 1.0, 1.0]));
        for name in ["complex64", "complex128"] {
            assert_eq!(read_header(&fixture(name)).unwrap().dtype, name);
            let array = read_npy(&fixture(name)).unwrap();
            let Values::Complex(values) = array.values() else { panic!("{name} isn't complex") };
            assert_eq!(values.iter().map(|v| (v.re, v.im)).collect::<Vec<_>>(),
                       (0..6).map(|n| (n as f64, 0.0)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn reads_other_layouts() {
        for name in ["fortran", "big_endian", "v2"] {
            assert_eq!(real(name), (vec![2, 3], vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), "{name}");
        }
    }

    #[test]
    fn reads_shapes() {
        assert_eq!(real("scalar"), (vec![], vec![7.5]));
        assert_eq!(real("empty"), (vec![0, 3], vec![]));
        let cube = read_npy(&fixture("cube")).unwrap();
        assert_eq!(cube.shape(), [2, 3, 4]);
        assert_eq!(cube.real().unwrap()[[1, 2, 3]], 23.0);
    }

    #[test]
    fn keeps_special_values() {
        let (_, values) = real("special");
        assert!(values[0].is_nan());
        assert_eq!(values[1..3], [f64::INFINITY, f64::NEG_INFINITY]);
        assert_eq!(values[3].to_bits(), (-0.0f64).to_bits());
    }

    /// A `float64` file.
    pub(crate) fn made(shape: &[usize], values: &[f64]) -> Vec<u8> {
        let sides: String = shape.iter().map(|side| format!("{side},")).collect();
        let data: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        file(&format!("{{'descr': '<f8', 'fortran_order': False, 'shape': ({sides}), }}"), &data)
    }

    /// A version 1 file with this header and these values.
    fn file(header: &str, data: &[u8]) -> Vec<u8> {
        let mut bytes = b"\x93NUMPY\x01\x00".to_vec();
        bytes.extend((header.len() as u16).to_le_bytes());
        bytes.extend(header.as_bytes());
        bytes.extend(data);
        bytes
    }

    #[test]
    fn refuses_damaged_files() {
        let good = fixture("float64");
        let too_large = ["(1000000000000,)", "(4294967296, 4294967296, 16)", "(99999999999999999999999,)",
                         "(18446744073709551615, 0)", "(1099511627776, 1099511627776, 0)", "(1000000000000, 0)"]
            .map(|shape| file(&format!("{{'descr': '<f8', 'fortran_order': False, 'shape': {shape}, }}"), &[0; 64]));
        let odd = ["", "{}", "{'descr': '<f8'}", "{'descr': [('a', '<f8')], 'fortran_order': False, 'shape': (1,), }",
                   "{'descr': '<U4', 'fortran_order': False, 'shape': (1,), }", "{'descr': '<f8', 'fortran_order': False, 'shape': (-1,), }"]
            .map(|header| file(header, &[0; 64]));
        let mut damaged = vec![Vec::new(), b"hello, world, this is text".to_vec(), good[..9].to_vec(), good[..40].to_vec(),
                               good[..good.len() - 1].to_vec(), fixture("object")];
        damaged.extend(too_large);
        damaged.extend(odd);
        for bytes in damaged {
            let problem = read_npy(&bytes).expect_err("reads a damaged file");
            assert!(problem.len() > 20 && problem != "not written yet", "{problem}");
        }
    }

    #[test]
    fn the_fingerprint_follows_the_contents() {
        let of = |name: &str| read_npy(&fixture(name)).unwrap().fingerprint();
        assert_eq!(of("fortran"), of("big_endian"));
        assert_ne!(of("fortran"), of("float64"));
        assert_ne!(of("scalar"), of("empty"));
    }
}
