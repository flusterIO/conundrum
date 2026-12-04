//! Small building blocks for Markdown output, shared by every element.

/// Prefixes every line: `first` on the first line, `rest` on the others.
pub fn prefix_lines(text: &str, first: &str, rest: &str) -> String {
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let prefix = if i == 0 { first } else { rest };
            if line.trim().is_empty() { prefix.trim_end().to_string() } else { format!("{}{}", prefix, line) }
        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// Indents every non-empty line by `n` spaces.
pub fn indent(text: &str, n: usize) -> String {
    let pad = " ".repeat(n);
    prefix_lines(text, &pad, &pad)
}

/// A Markdown list item: `marker heading`, with any body indented under it.
pub fn list_item(marker: &str, heading: &str, body: Option<&str>) -> String {
    let mut s = format!("{} {}", marker, heading.trim());
    if let Some(body) = body {
        let body = body.trim_matches('\n');
        if !body.trim().is_empty() {
            s += "\n";
            s += &indent(body, crate::output::text::ansi::visible_width(marker) + 1);
        }
    }
    s
}

/// A block quote: `> ` before every line.
pub fn blockquote(text: &str) -> String {
    prefix_lines(text.trim_matches('\n'), "> ", "> ")
}

/// Makes text safe inside a Markdown table cell.
pub fn table_cell(text: &str) -> String {
    text.trim().replace('|', "\\|").replace("\r\n", " ").replace('\n', " ")
}

/// Surrounds a block-level element with blank lines, so it stays separate from its neighbours.
pub fn block(text: &str) -> String {
    format!("\n\n{}\n\n", text.trim_matches('\n'))
}

/// Collapses runs of three or more newlines (left by blank-line padding) to two, and trims the
/// document's ends.
pub fn tidy_document(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut newlines = 0;
    for c in text.chars() {
        if c == '\n' {
            newlines += 1;
            if newlines <= 2 {
                out.push(c);
            }
        } else {
            newlines = 0;
            out.push(c);
        }
    }
    format!("{}\n", out.trim_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests_list_bodies() {
        assert_eq!(list_item("-", "Heading", Some("- child\n- other")), "- Heading\n  - child\n  - other");
    }

    #[test]
    fn quotes_every_line() {
        assert_eq!(blockquote("a\n\nb"), "> a\n>\n> b");
    }

    #[test]
    fn tidies_blank_lines() {
        assert_eq!(tidy_document("\n\n# A\n\n\n\nText\n\n"), "# A\n\nText\n");
    }
}
