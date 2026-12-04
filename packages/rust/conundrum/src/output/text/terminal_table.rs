//! Box-drawn tables for the terminal target, wrapping cells so the table fits the terminal.

use super::ansi;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Columns are never squeezed below this, unless their content is narrower.
const MIN_COLUMN_WIDTH: usize = 6;

/// Column widths that fit `available` characters of content: columns that fit their share keep
/// their natural width, and the space left is split evenly between the rest.
fn fit_widths(natural: &[usize], available: usize) -> Vec<usize> {
    if natural.iter().sum::<usize>() <= available {
        return natural.to_vec();
    }
    let mut widths = vec![0; natural.len()];
    let mut open: Vec<usize> = (0..natural.len()).collect();
    let mut remaining = available;
    while !open.is_empty() {
        let share = remaining / open.len();
        let (fits, rest): (Vec<usize>, Vec<usize>) = open.iter().partition(|&&i| natural[i] <= share);
        if fits.is_empty() {
            let extra = remaining % open.len();
            for (n, &i) in open.iter().enumerate() {
                widths[i] = (share + usize::from(n < extra)).max(MIN_COLUMN_WIDTH.min(natural[i]));
            }
            break;
        }
        for &i in &fits {
            widths[i] = natural[i];
            remaining -= natural[i];
        }
        open = rest;
    }
    widths
}

/// Draws a table, wrapping cells so it's at most `max_width` columns wide when it can be. Rows
/// are separated by lines when any cell wraps, so wrapped rows stay easy to tell apart.
pub fn render_table(heading: &[String], rows: &[Vec<String>], alignments: &[Align], max_width: Option<usize>)
                    -> String {
    let columns = std::iter::once(heading).chain(rows.iter().map(Vec::as_slice)).map(|r| r.len()).max().unwrap_or(0);
    if columns == 0 {
        return String::new();
    }
    let heading: Vec<String> = (0..columns).map(|i| ansi::bold(heading.get(i).map(String::as_str).unwrap_or("")))
                                           .collect();
    let natural: Vec<usize> = (0..columns).map(|i| {
                                              std::iter::once(&heading).chain(rows.iter())
                                                                       .filter_map(|r| r.get(i))
                                                                       .map(|c| {
                                                                           c.lines()
                                                                            .map(ansi::visible_width)
                                                                            .max()
                                                                            .unwrap_or(0)
                                                                       })
                                                                       .max()
                                                                       .unwrap_or(0)
                                          })
                                          .collect();
    // Each column adds a space either side and a bar; one more bar closes the row.
    let chrome = columns * 3 + 1;
    let widths = match max_width {
        Some(max) => fit_widths(&natural, max.saturating_sub(chrome)),
        None => natural,
    };

    let wrap_row = |cells: &[String]| -> Vec<Vec<String>> {
        (0..columns).map(|i| ansi::wrap(cells.get(i).map(String::as_str).unwrap_or(""), widths[i])).collect()
    };
    let heading = wrap_row(&heading);
    let rows: Vec<Vec<Vec<String>>> = rows.iter().map(|r| wrap_row(r)).collect();
    let height = |row: &Vec<Vec<String>>| row.iter().map(Vec::len).max().unwrap_or(1);
    let separate_rows = rows.iter().any(|r| height(r) > 1);

    let border = |left: &str, middle: &str, right: &str| {
        ansi::dim(&format!("{}{}{}",
                           left,
                           widths.iter().map(|w| "─".repeat(w + 2)).collect::<Vec<String>>().join(middle),
                           right))
    };
    let bar = ansi::dim("│");
    let draw_row = |row: &Vec<Vec<String>>, out: &mut Vec<String>| {
        for line in 0..height(row) {
            let cells: Vec<String> = row.iter()
                                        .enumerate()
                                        .map(|(i, cell)| {
                                            let text = cell.get(line).map(String::as_str).unwrap_or("");
                                            let space = widths[i].saturating_sub(ansi::visible_width(text));
                                            let padded = match alignments.get(i) {
                                                Some(Align::Right) => format!("{}{}", " ".repeat(space), text),
                                                Some(Align::Center) => format!("{}{}{}",
                                                                               " ".repeat(space / 2),
                                                                               text,
                                                                               " ".repeat(space - space / 2)),
                                                _ => format!("{}{}", text, " ".repeat(space)),
                                            };
                                            format!(" {} ", padded)
                                        })
                                        .collect();
            out.push(format!("{}{}{}", bar, cells.join(bar.as_str()), bar));
        }
    };

    let mut out = vec![border("┌", "┬", "┐")];
    draw_row(&heading, &mut out);
    out.push(border("├", "┼", "┤"));
    for (n, row) in rows.iter().enumerate() {
        if separate_rows && n > 0 {
            out.push(border("├", "┼", "┤"));
        }
        draw_row(row, &mut out);
    }
    out.push(border("└", "┴", "┘"));
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn narrow_tables_keep_their_natural_widths() {
        let t = render_table(&s(&["A", "B"]), &[s(&["one", "two"])], &[], Some(80));
        assert_eq!(ansi::strip(&t), "┌─────┬─────┐\n│ A   │ B   │\n├─────┼─────┤\n│ one │ two │\n└─────┴─────┘");
    }

    #[test]
    fn wide_tables_wrap_to_fit() {
        let long = "A few details about the Conundrum transpiler that drives Fluster. If you ever want to take your \
                    notes elsewhere, this free and open-source tool can convert everything back to markdown.";
        let t = render_table(&s(&["Trigger", "Desc"]),
                             &[s(&["Docs??", "Takes you back here."]), s(&["Conundrum??", long])],
                             &[],
                             Some(60));
        let plain = ansi::strip(&t);
        for line in plain.lines() {
            assert_eq!(line.chars().count(), 60, "{}", line);
        }
        assert!(plain.contains("│ Conundrum?? │ A few details"));
        // Wrapped rows are separated.
        assert_eq!(plain.matches('├').count(), 2);
    }

    #[test]
    fn fit_keeps_narrow_columns_and_shares_the_rest() {
        assert_eq!(fit_widths(&[10, 100], 50), vec![10, 40]);
        assert_eq!(fit_widths(&[100, 100], 50), vec![25, 25]);
        assert_eq!(fit_widths(&[3, 4], 50), vec![3, 4]);
    }
}
