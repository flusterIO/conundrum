//! Cuts a table's line into the source of each cell, before any of it is parsed, so nothing in
//! one cell (emphasis, code, math) can reach into the next.

use std::borrow::Cow;

use crate::parsers::parsers_shared::escape_handling::ESCAPE_CHAR;

/// The end of the code span or inline math that starts at `start`, if one does. A `|` inside
/// either belongs to the cell.
fn span_end(line: &str, start: usize) -> Option<usize> {
    let marker = line.as_bytes()[start];
    if marker != b'`' && marker != b'$' {
        return None;
    }
    let rest = &line[start + 1..];
    match marker {
        b'`' => rest.find('`').map(|i| start + 1 + i + 1),
        _ => {
            // As in Pandoc, so `| $5 | $10 |` is two prices: the opening `$` is followed by a
            // non-space, and the closing one follows a non-space and isn't followed by a digit.
            if rest.starts_with(char::is_whitespace) {
                return None;
            }
            let close = start + 1 + rest.find('$')?;
            let before = line[..close].chars().next_back()?;
            let after = line[close + 1..].chars().next();
            let is_math = close > start + 1
                          && !before.is_whitespace()
                          && !after.is_some_and(|c| c.is_ascii_digit());
            is_math.then_some(close + 1)
        }
    }
}

/// The cells of one line, trimmed, or `None` if it doesn't start with `|`. The closing `|` is
/// optional. An escaped `\|` stays in its cell as written.
pub fn split_row(line: &str) -> Option<Vec<&str>> {
    let line = line.trim_end();
    if !line.starts_with('|') {
        return None;
    }
    let mut cells = Vec::new();
    let mut cell_start = 1;
    let mut skip_until = 1;
    for (i, c) in line.char_indices().skip(1) {
        if i < skip_until {
            continue;
        }
        if c == ESCAPE_CHAR {
            skip_until = i + 1 + line[i + 1..].chars().next().map_or(0, char::len_utf8);
        } else if c == '|' {
            cells.push(line[cell_start..i].trim());
            cell_start = i + 1;
        } else if let Some(end) = span_end(line, i) {
            skip_until = end;
        }
    }
    if cell_start < line.len() {
        cells.push(line[cell_start..].trim());
    }
    (!cells.is_empty()).then_some(cells)
}

/// Code spans show backslashes as written, so the `\|` that keeps a pipe in its cell has to be
/// undone inside them. Elsewhere it's an ordinary escape, and in math it means `‖`.
pub fn unescape_code_pipes(cell: &str) -> Cow<'_, str> {
    if !cell.contains("\\|") {
        return Cow::Borrowed(cell);
    }
    let parts: Vec<&str> = cell.split('`').collect();
    let out: Vec<String> = parts.iter()
                                .enumerate()
                                .map(|(i, part)| {
                                    // odd parts sit between two backticks
                                    if i % 2 == 1 && i + 1 < parts.len() {
                                        part.replace("\\|", "|")
                                    } else {
                                        part.to_string()
                                    }
                                })
                                .collect();
    Cow::Owned(out.join("`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_bare_pipes_only() {
        assert_eq!(split_row(r"| a \| b | `c|d` | $|x|$ |"),
                   Some(vec![r"a \| b", "`c|d`", "$|x|$"]));
    }

    #[test]
    fn keeps_empty_cells() {
        assert_eq!(split_row("| | |"), Some(vec!["", ""]));
        assert_eq!(split_row("||"), Some(vec![""]));
        assert_eq!(split_row("|"), None);
    }

    #[test]
    fn needs_a_leading_pipe() {
        assert_eq!(split_row("a | b"), None);
    }

    #[test]
    fn an_escape_before_a_multibyte_character_is_safe() {
        assert_eq!(split_row("| \\é | ü\\"), Some(vec!["\\é", "ü\\"]));
    }
}
