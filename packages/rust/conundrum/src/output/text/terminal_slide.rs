//! A presentation's slide for the terminal target: its content in a rounded box drawn by
//! `boxy-cli`, with the slide's number in a header above a divider.
//!
//! `boxy-cli` measures and wraps the text it's given and colors each line itself, and it doesn't
//! know about escape sequences: styled text would be measured with its escapes and could be cut
//! in the middle of one. So the content is wrapped here, styles intact, and `boxy-cli` draws the
//! box around placeholders of the same widths, which are then swapped for the styled lines.

use crate::output::text::ansi;

/// The widest a slide's box gets, in columns, however wide the terminal.
pub const MAX_SLIDE_WIDTH: usize = 96;

/// The width used when the terminal's isn't known.
pub const DEFAULT_SLIDE_WIDTH: usize = 80;

/// Columns of padding on each side of the content, inside the box.
const PAD_X: usize = 3;

/// Stands for one visible column of a styled line while `boxy-cli` lays out the box. A private
/// use character: one column wide, and never in a note's text.
const PLACEHOLDER: char = '\u{E000}';

/// The box's width for a terminal `terminal_width` columns wide.
pub fn slide_width(terminal_width: Option<usize>) -> usize {
    terminal_width.unwrap_or(DEFAULT_SLIDE_WIDTH).clamp(24, MAX_SLIDE_WIDTH)
}

/// The columns a slide's content can use inside a box `width` columns wide.
fn content_width(width: usize) -> usize {
    // `boxy-cli` leaves the box's two borders, the padding, and two more columns.
    width.saturating_sub(2 + 2 * PAD_X + 2).max(1)
}

/// `body` (text styled for the terminal) in a box `width` columns wide, with `header` (plain
/// text, which `boxy-cli` colors) above it.
pub fn boxed_slide(header: &str, body: &str, width: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in body.lines() {
        if is_blank(line) {
            // One blank line between blocks, however much padding the blocks brought with them.
            if lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(String::new());
            }
        } else {
            // A wrapped list item's next lines line up with its text, under the marker's end.
            let indent = hanging_indent(&ansi::strip(line));
            let columns = content_width(width);
            let width = if indent < columns / 2 { columns - indent } else { columns };
            let indent = if width < columns { indent } else { 0 };
            for (i, wrapped) in ansi::wrap(line, width).into_iter().filter(|l| !is_blank(l)).enumerate() {
                lines.push(if i == 0 { wrapped } else { format!("{}{}", " ".repeat(indent), wrapped) });
            }
        }
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    draw(header, &lines, width)
}

/// The columns before a list item's text: its indentation and marker (`•`, `☐`, `1.`, …) with the
/// space after it. Zero for a line that isn't a list item.
fn hanging_indent(plain: &str) -> usize {
    let text = plain.trim_start_matches(' ');
    let leading = plain.chars().count() - text.chars().count();
    let marker: String = match text.chars().next() {
        Some(c) if c.is_ascii_digit() => {
            let digits: String = text.chars().take_while(|c| c.is_ascii_digit()).collect();
            match text[digits.len()..].chars().next() {
                Some('.') | Some(')') => format!("{}.", digits),
                _ => return 0,
            }
        }
        Some(c @ ('•' | '◦' | '-' | '*' | '☐' | '✔' | '◐' | '!' | '?' | '│')) => c.to_string(),
        _ => return 0,
    };
    let rest = &text[marker.len()..];
    if rest.starts_with(' ') { leading + marker.chars().count() + 1 } else { 0 }
}

/// True for a line that shows nothing: white space and escape sequences only.
fn is_blank(line: &str) -> bool {
    ansi::strip(line).trim().is_empty()
}

#[cfg(not(target_arch = "wasm32"))]
fn draw(header: &str, lines: &[String], width: usize) -> String {
    use boxy_cli::prelude::{BoxAlign, BoxPad, BoxType, Boxy};

    let columns = content_width(width);
    // A blank line above the content, to match the one `boxy-cli` leaves below it.
    let rows: Vec<&str> = std::iter::once("").chain(lines.iter().map(String::as_str)).collect();

    let mut b = Boxy::new(BoxType::Rounded, "#6b7280");
    b.set_width(width);
    b.set_padding(BoxPad::uniform(0), BoxPad::vh(0, PAD_X));
    b.add_text_sgmt(header, "#9ca3af", BoxAlign::Left);
    // `boxy-cli` puts a blank line between the lines it's given, and trims them, so the content
    // goes in as one unbroken run of placeholders, a full row of them for each line: it breaks
    // the run into exactly those rows.
    b.add_text_sgmt(&PLACEHOLDER.to_string().repeat(columns * rows.len()), "#e5e7eb", BoxAlign::Left);

    // Swap each row of placeholders, in order, for its line, padded to the row's width. The line
    // starts in the terminal's own color rather than the one `boxy-cli` gave the placeholders.
    let mut next = rows.iter();
    b.render(width)
     .into_iter()
     .map(|row| match (row.find(PLACEHOLDER), row.rfind(PLACEHOLDER), next.clone().next()) {
         (Some(start), Some(end), Some(_)) => {
             let line = next.next().copied().unwrap_or_default();
             let pad = " ".repeat(columns.saturating_sub(ansi::visible_width(line)));
             format!("{}\x1b[39m{}{}{}", &row[..start], line, pad, &row[end + PLACEHOLDER.len_utf8()..])
         }
         _ => row,
     })
     .collect::<Vec<String>>()
     .join("\n")
}

/// Without `boxy-cli` (wasm builds): the header and content between rules.
#[cfg(target_arch = "wasm32")]
fn draw(header: &str, lines: &[String], width: usize) -> String {
    format!("{}\n{}\n\n{}\n{}", ansi::rule(width), ansi::dim(header), lines.join("\n"), ansi::rule(width))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_content_in_a_box() {
        let out = boxed_slide("Slide 1 of 2", "# Title\n\nSome text", 40);
        let plain = ansi::strip(&out);
        let rows: Vec<&str> = plain.lines().collect();
        assert!(rows.first().is_some_and(|r| r.starts_with('╭')), "{plain}");
        assert!(rows.last().is_some_and(|r| r.starts_with('╰')), "{plain}");
        assert!(plain.contains("Slide 1 of 2"));
        assert!(plain.contains("# Title"));
        assert!(plain.contains("Some text"));
        assert!(!out.contains(PLACEHOLDER));
        // Every row is as wide as the box, so the right border lines up.
        for row in &rows {
            assert_eq!(row.chars().count(), 40, "{row:?}");
        }
    }

    #[test]
    fn keeps_styles_and_alignment() {
        let body = format!("{} and more", ansi::bold("Bold"));
        let out = boxed_slide("1 / 1", &body, 30);
        assert!(out.contains(&ansi::bold("Bold")));
        for row in ansi::strip(&out).lines() {
            assert_eq!(row.chars().count(), 30, "{row:?}");
        }
    }

    #[test]
    fn wrapped_list_items_hang_under_their_text() {
        assert_eq!(hanging_indent("• One"), 2);
        assert_eq!(hanging_indent("  12. Twelve"), 6);
        assert_eq!(hanging_indent("Plain text"), 0);
        let out = ansi::strip(&boxed_slide("1 / 1", &format!("• {}", "word ".repeat(20)), 40));
        let rows: Vec<&str> = out.lines().filter(|r| r.contains("word")).collect();
        assert!(rows.len() > 1, "{out}");
        assert!(rows[1].starts_with("│     word"), "{out}");
    }

    #[test]
    fn wraps_long_lines_inside_the_box() {
        let body = "word ".repeat(40);
        let out = ansi::strip(&boxed_slide("1 / 1", &body, 32));
        assert!(out.lines().count() > 6);
        for row in out.lines() {
            assert_eq!(row.chars().count(), 32, "{row:?}");
        }
    }
}
