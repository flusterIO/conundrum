//! Turns Rhai values into text for notes.

use rhai::Dynamic;

/// Formats a block's value for display. `None` for `()`, which means "nothing to show".
pub fn format_dynamic(value: &Dynamic) -> Option<String> {
    if value.is_unit() {
        return None;
    }
    Some(format_value(value, false))
}

/// The most array or map items shown before eliding the rest.
const MAX_ITEMS: usize = 50;

fn format_value(value: &Dynamic, nested: bool) -> String {
    if value.is_float() {
        if let Ok(f) = value.as_float() {
            return format_float(f as f64);
        }
    }
    if value.is_int() {
        if let Ok(i) = value.as_int() {
            return i.to_string();
        }
    }
    if value.is_string() {
        let s = value.clone().into_string().unwrap_or_default();
        return if nested { format!("{:?}", s) } else { s };
    }
    if value.is_array() {
        let items = value.clone().into_array().unwrap_or_default();
        let mut parts: Vec<String> = items.iter().take(MAX_ITEMS).map(|v| format_value(v, true)).collect();
        if items.len() > MAX_ITEMS {
            parts.push(format!("… {} more", items.len() - MAX_ITEMS));
        }
        return format!("[{}]", parts.join(", "));
    }
    // Symbolic expressions and numeric functions from `cdrm_math`, which Rhai would otherwise show
    // by type name.
    if let Some(e) = value.clone().try_cast::<cdrm_math::Expr>() {
        return e.to_string();
    }
    if let Some(f) = value.clone().try_cast::<cdrm_math::NumericFn>() {
        return format!("NumericFn({})", f.vars().join(", "));
    }
    if let Some(code) = value.read_lock::<cdrm_math::Code>() {
        return code.source.trim_end().to_string();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::ecosystem::modules::builtin::table::{Table, TableColumn};
        if let Some(table) = value.read_lock::<Table>() {
            return table.shown(nested);
        }
        if let Some(column) = value.read_lock::<TableColumn>() {
            return column.shown(|v| format_value(v, true));
        }
    }
    if let Some(array) = value.read_lock::<crate::ecosystem::arrays::nd_array::NdArray>() {
        return if nested { array.to_string() } else { super::array_functions::shown(&array) };
    }
    if let Some(text) = crate::ecosystem::modules::builtin::shown(value) {
        return text;
    }
    if value.is_map() {
        if let Some(map) = value.clone().try_cast::<rhai::Map>() {
            let mut parts: Vec<String> = map.iter()
                                            .take(MAX_ITEMS)
                                            .map(|(k, v)| format!("{}: {}", k, format_value(v, true)))
                                            .collect();
            if map.len() > MAX_ITEMS {
                parts.push(format!("… {} more", map.len() - MAX_ITEMS));
            }
            return format!("#{{{}}}", parts.join(", "));
        }
    }
    value.to_string()
}

/// Up to 10 significant digits, without trailing zeros; scientific notation for very large or
/// small magnitudes.
pub fn format_float(f: f64) -> String {
    if f.is_nan() {
        return "NaN".to_string();
    }
    if f.is_infinite() {
        return if f > 0.0 { "∞".to_string() } else { "-∞".to_string() };
    }
    if f == 0.0 {
        return "0".to_string();
    }
    let magnitude = f.abs();
    if !(1e-4..1e15).contains(&magnitude) {
        return format!("{:.6e}", f).replace("e", "×10^");
    }
    let digits_before_point = magnitude.log10().floor() as i32 + 1;
    let decimals = (10 - digits_before_point).clamp(0, 10) as usize;
    let s = format!("{:.*}", decimals, f);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_floats_without_noise() {
        assert_eq!(format_float(0.1 + 0.2), "0.3");
        assert_eq!(format_float(2.0), "2");
        assert_eq!(format_float(-1.5), "-1.5");
        assert_eq!(format_float(3.14159265358979), "3.141592654");
    }
}

/// Escapes text for HTML content and attributes.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
