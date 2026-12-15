//! Pipe tables compile to real `<table>` markup inside `<cdrm-table>`, so cells keep whatever
//! the compiler rendered in them (math, links, emphasis).

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::ConundrumCompileTarget,
};

fn html(content: &str) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target: ConundrumCompileTarget::Html,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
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
