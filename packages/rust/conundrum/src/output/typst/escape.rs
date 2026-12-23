//! Writing a note's text into Typst source so it prints exactly as it was written.

/// Text as Typst markup. Every ASCII punctuation character except quotes gets a backslash, whether
/// or not it means something where it stands: `#`, `$` and `@` always do, `=` and `-` only at the
/// start of a line, `//` only as a pair. Quotes are left alone, so Typst curls them.
pub fn text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        if c.is_ascii_punctuation() && !matches!(c, '"' | '\'') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Text as a Typst string, with its quotes.
pub fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A Typst string, or `none`.
pub fn optional_string(text: Option<&str>) -> String {
    text.map(string).unwrap_or_else(|| String::from("none"))
}

/// Typst markup as a content block. Its brackets are balanced because [`text`] escapes the note's.
pub fn content(markup: &str) -> String {
    format!("[{}]", markup.trim())
}

/// A content block, or `none` when there's nothing in it.
pub fn optional_content(markup: Option<&str>) -> String {
    markup.filter(|m| !m.trim().is_empty()).map(content).unwrap_or_else(|| String::from("none"))
}

/// A Typst array. The trailing comma keeps an array of one from being read as its item.
pub fn array(items: impl IntoIterator<Item = String>) -> String {
    let items: Vec<String> = items.into_iter().collect();
    if items.is_empty() { String::from("()") } else { format!("({},)", items.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_what_typst_would_read() {
        assert_eq!(text("a #b $5 // c"), "a \\#b \\$5 \\/\\/ c");
        assert_eq!(text("\"don't\""), "\"don't\"");
        assert_eq!(string("a\\b\n\"c\""), "\"a\\\\b\\n\\\"c\\\"\"");
        assert_eq!(array([String::from("1")]), "(1,)");
    }
}
