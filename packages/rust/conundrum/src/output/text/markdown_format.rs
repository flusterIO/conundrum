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

/// Collapses runs of blank lines (left by blank-line padding) to one, and trims the document's ends.
/// Fenced code keeps its own.
pub fn tidy_document(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for line in text.split('\n') {
        if fence.is_none() && line.is_empty() && lines.last().is_some_and(|last| last.is_empty()) {
            continue;
        }
        lines.push(line);
        fence = match (fence, code_fence(line)) {
            // It's closed by at least as many of the same, with nothing after them.
            (Some((mark, count)), Some((m, n, rest))) if m == mark && n >= count && rest.trim().is_empty() => None,
            (None, Some((mark, count, _))) => Some((mark, count)),
            (fence, _) => fence,
        };
    }
    format!("{}\n", lines.join("\n").trim_matches('\n'))
}

/// The mark that opens or closes fenced code, how many there are, and what's after them.
fn code_fence(line: &str) -> Option<(char, usize, &str)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let rest = line.trim_start_matches(mark);
    let count = line.len() - rest.len();
    // "```x```" is code inside a line.
    (count >= 3 && !(mark == '`' && rest.contains('`'))).then_some((mark, count, rest))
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

    #[test]
    fn code_keeps_its_blank_lines() {
        let code = "````md\na\n\n\n```\n\n\nb\n````";
        assert_eq!(tidy_document(&format!("Text\n\n\n\n{code}\n\n\n\nText")), format!("Text\n\n{code}\n\nText\n"));
        assert_eq!(tidy_document("~~~\na\n\n\nb\n~~~\n"), "~~~\na\n\n\nb\n~~~\n");
    }
}
