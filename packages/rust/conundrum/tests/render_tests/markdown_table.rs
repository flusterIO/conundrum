//! Pipe tables compile to real `<table>` markup inside `<cdrm-table>`, so cells keep whatever
//! the compiler rendered in them (math, links, emphasis).

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::ConundrumCompileTarget,
};

fn compile(content: &str, target: ConundrumCompileTarget) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
}

fn html(content: &str) -> String {
    compile(content, ConundrumCompileTarget::Html)
}

/// Opening tags of exactly this element (`<th` alone would also count `<thead`).
fn count(html: &str, tag: &str) -> usize {
    html.matches(&format!("<{tag}>")).count() + html.matches(&format!("<{tag} ")).count()
}

#[test]
fn each_row_is_its_own_table_row() {
    let out = html("| a | b |\n| --- | --- |\n| one | two |\n| three | four |\n");
    assert!(out.contains("<cdrm-table"), "{}", out);
    assert_eq!(count(&out, "tr"), 3, "{}", out);
    assert_eq!(count(&out, "th"), 2, "{}", out);
    assert_eq!(count(&out, "td"), 4, "{}", out);
    assert!(out.contains("<thead>") && out.contains("<tbody>"), "{}", out);
    assert!(!out.contains("csv="), "{}", out);
}

#[test]
fn math_and_quotes_in_cells_are_rendered_in_place() {
    let out = html("| formula | said |\n| --- | --- |\n| $x^2$ | \"hi\" |\n");
    assert!(out.contains("class=\"katex"), "{}", out);
    assert!(!out.contains("$x^2$"), "{}", out);
    assert!(out.contains("hi"), "{}", out);
}

#[test]
fn a_column_mixing_numbers_and_text_compiles() {
    let out = html("| n |\n| --- |\n| 1 |\n| two |\n| 3.5 |\n");
    assert_eq!(count(&out, "td"), 3, "{}", out);
}

#[test]
fn empty_and_repeated_headings_keep_every_row() {
    let out = html("| | |\n| --- | --- |\n| Names | `Logic` |\n| Placement | Block |\n");
    assert_eq!(count(&out, "td"), 4, "{}", out);
    assert!(out.contains("Placement"), "{}", out);
}

#[test]
fn column_alignment_reaches_the_cells() {
    let out = html("| a | b | c |\n| :--- | :---: | ---: |\n| x | y | z |\n");
    assert!(out.contains("text-center"), "{}", out);
    assert!(out.contains("text-right"), "{}", out);
}

/// The inner HTML of every cell, row by row (the heading row first).
fn cells(content: &str) -> Vec<Vec<String>> {
    let out = html(content);
    out.split("</tr>")
       .filter_map(|row| row.split_once("<tr>").map(|(_, cells)| cells))
       .map(|row| {
           row.split("</t")
              .filter_map(|cell| {
                  let start = cell.find("<td").or_else(|| cell.find("<th"))?;
                  let cell = &cell[start..];
                  cell.split_once('>').map(|(_, inner)| inner.trim().to_string())
              })
              .collect()
       })
       .collect()
}

/// The body cells of a one-column-per-source table with `n` columns.
fn body(row: &str, columns: usize) -> Vec<String> {
    let heading = "| h ".repeat(columns);
    let rule = "| --- ".repeat(columns);
    let table = cells(&format!("{heading}|\n{rule}|\n{row}\n"));
    assert_eq!(table.len(), 2, "{row} -> {table:?}");
    table[1].clone()
}

/// What a reader sees: the markup removed. For cells with highlighted code.
fn visible(html: &str) -> String {
    let mut inside_tag = false;
    html.chars()
        .filter(|&c| {
            let keep = !inside_tag && c != '<';
            inside_tag = (inside_tag || c == '<') && c != '>';
            keep
        })
        .collect::<String>()
        .trim()
        .to_string()
}

// MARK: underscores

#[test]
fn underscores_in_names_stay_underscores() {
    assert_eq!(body("| my_var | other_var |", 2), ["my_var", "other_var"]);
    assert_eq!(body("| snake_case_name | __init__.py |", 2)[0], "snake_case_name");
    assert_eq!(body("| a_b and c_d | x |", 2)[0], "a_b and c_d");
    assert_eq!(body("| trailing_ | _leading |", 2), ["trailing_", "_leading"]);
}

#[test]
fn a_heading_with_underscores_is_still_a_table() {
    let table = cells("| user_id | created_at |\n| --- | --- |\n| 1 | 2 |\n");
    assert_eq!(table, [["user_id", "created_at"], ["1", "2"]]);
}

#[test]
fn underscore_emphasis_still_works_inside_one_cell() {
    let row = body("| _word_ | __strong__ | _file_name_ |", 3);
    assert_eq!(row[0], "<span class=\"italic\">word</span>");
    assert!(row[1].contains("strong") && !row[1].contains('_'), "{row:?}");
    assert!(row[2].contains("file_name"), "{row:?}");
}

#[test]
fn underscores_in_paragraph_names_are_not_italics() {
    let out = html("Set user_id and created_at first.\n");
    assert!(out.contains("user_id and created_at"), "{out}");
}

#[test]
fn underscores_in_code_math_and_links() {
    let row = body("| `a_b` | $x_i + y_j$ | [a_link](https://x.com/a_b_c) | https://x.com/d_e_f |", 4);
    assert!(row[0].contains("a_b"), "{row:?}");
    assert!(row[1].contains("katex") && !row[1].contains("italic"), "{row:?}");
    assert!(row[2].contains("href=\"https://x.com/a_b_c\""), "{row:?}");
    assert_eq!(row[3], "https://x.com/d_e_f");
}

// MARK: pipes

#[test]
fn emphasis_never_crosses_cells() {
    assert_eq!(body("| 2 * 3 | 4 * 5 |", 2), ["2 * 3", "4 * 5"]);
    assert_eq!(body("| ~~a | b~~ |", 2), ["~~a", "b~~"]);
    assert_eq!(body("| `a | b |", 2), ["`a", "b"]);
}

#[test]
fn escaped_pipes_are_text() {
    assert_eq!(body(r"| a \| b | c |", 2), ["a | b", "c"]);
    let row = body(r"| `x \| y` | z |", 2);
    assert_eq!(visible(&row[0]), "x | y");
}

#[test]
fn pipes_inside_code_and_math_do_not_split() {
    let row = body(r"| $|x|$ | $\|v\|$ | `a|b` |", 3);
    assert!(row[0].contains("katex") && row[1].contains("katex"), "{row:?}");
    assert_eq!(visible(&row[2]), "a|b");
}

#[test]
fn prices_are_not_math() {
    assert_eq!(body("| $5 | $10 |", 2), ["$5", "$10"]);
}

// MARK: shape

#[test]
fn the_closing_pipe_is_optional() {
    let table = cells("| a | b\n| --- | ---\n| 1 | 2\n");
    assert_eq!(table, [["a", "b"], ["1", "2"]]);
}

#[test]
fn short_rows_are_padded_and_long_rows_trimmed() {
    let table = cells("| a | b | c |\n|---|---|---|\n| 1 |\n| 1 | 2 | 3 | 4 |\n| x | y | z |\n");
    assert_eq!(table[1], ["1", "", ""]);
    assert_eq!(table[2], ["1", "2", "3"]);
    assert_eq!(table[3], ["x", "y", "z"]);
}

#[test]
fn a_table_may_have_only_its_heading() {
    let out = html("| a | b |\n| --- | --- |\n\nAfter.\n");
    assert!(out.contains("<cdrm-table"), "{out}");
    assert!(out.contains("After."), "{out}");
}

#[test]
fn trailing_spaces_and_windows_line_endings() {
    let table = cells("| a | b |  \r\n| --- | --- |\t\r\n| 1 | 2 | \r\n| 3 | 4 |");
    assert_eq!(table, [["a", "b"], ["1", "2"], ["3", "4"]]);
}

#[test]
fn text_around_and_between_tables_survives() {
    let out = html("Before.\n| a |\n| - |\n| 1 |\nAfter.\n\n| b |\n| - |\n| 2 |\n");
    assert_eq!(out.matches("<cdrm-table").count(), 2, "{out}");
    assert!(out.contains("Before.") && out.contains("After."), "{out}");
}

#[test]
fn lines_with_pipes_that_are_not_tables_are_left_alone() {
    for source in ["| not a table\n", "| a | b |\n| c | d |\n", "| a | b |\n| --- |\n", "a | b\n"] {
        let out = html(source);
        assert!(!out.contains("<cdrm-table"), "{source} -> {out}");
        assert!(out.contains('|'), "{source} -> {out}");
    }
}

#[test]
fn numbers_are_shown_as_written() {
    assert_eq!(body("| 3.50 | 007 | 1,000 | 1e6 | -2 | +5 | 2. |", 7),
               ["3.50", "007", "1,000", "1e6", "-2", "+5", "2."]);
}

#[test]
fn unicode_and_wide_tables() {
    assert_eq!(body("| Δx = ½ | 漢字 | 🎉 |", 3), ["Δx = ½", "漢字", "🎉"]);
    let row = format!("|{}", " v |".repeat(40));
    assert_eq!(body(&row, 40).len(), 40);
}

#[test]
fn a_note_link_in_a_cell() {
    let row = body("| [my_note](note:My_Note#a_b) | x |", 2);
    assert!(row[0].contains("data-note-id-referencing=\"My_Note\" data-dom-id=\"a_b\""), "{row:?}");
}

// MARK: inside other blocks

#[test]
fn a_table_inside_a_component() {
    let out = html("<Admonition type=\"info\">\n\n| a_b | c |\n| --- | --- |\n| 1 | 2 |\n\n</Admonition>\n");
    assert!(out.contains("<cdrm-table"), "{out}");
    assert!(out.contains("a_b"), "{out}");
}

#[test]
fn markdown_output_round_trips() {
    let out = compile("| a_b | c |\n| :-- | --: |\n| $x_1$ | y \\| z |\n", ConundrumCompileTarget::Markdown);
    assert!(out.contains("| a_b | c |"), "{out}");
    assert!(out.contains("| :--- | ---: |"), "{out}");
    assert!(out.contains("y \\| z"), "{out}");
}

/// A whole number among decimals in one column used to panic the dataframe conversion, which
/// the apps reported as a threading error.
#[test]
fn a_whole_number_among_decimals_renders() {
    let source = "| height_m | group_velocity_ms |\n| --- | --- |\n| 5.62 | 2.04332e+08 |\n| 7 | 2.04332e+08 |\n| 9.87 | 2.04332e+08 |\n";
    let out = run_conundrum_lang(source);
    assert!(out.contains("height_m"), "{out}");
    assert!(out.contains("9.87"), "{out}");
}

fn run_conundrum_lang(content: &str) -> String {
    conundrum_lang::lang::runtime::run_conundrum::run_conundrum(
        conundrum_lang::lang::runtime::run_conundrum::ParseConundrumOptions {
            content: content.to_string(),
            target: conundrum_lang::lang::runtime::state::parse_state::ConundrumCompileTarget::Html,
            trusted: true,
            ..Default::default()
        },
    )
    .expect("Compiles")
    .content
}
