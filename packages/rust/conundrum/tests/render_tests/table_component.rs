//! `<Table>` compiles to the `<cdrm-table>` web component.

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

const NOTE: &str = "# Results\n\n<Table caption=\"Trials\" noFilter>\ntrial,speed (m/s)\n1,3.2\n2,4.1\n</Table>\n\nAfter the table.\n";

#[test]
fn table_compiles_to_the_web_component() {
    let html = compile(NOTE, ConundrumCompileTarget::Html);
    println!("{}", html);
    assert!(html.contains("<cdrm-table"), "{}", html);
    assert!(html.contains("caption=\"Trials\""), "{}", html);
    assert!(html.contains(" no-filter"), "{}", html);
    assert!(html.contains("trial,speed (m/s)&#10;1,3.2") || html.contains("trial,speed (m/s)\n1,3.2"), "{}", html);
    assert!(html.contains("After the table."), "{}", html);
}

#[test]
fn table_falls_back_to_markdown() {
    let md = compile(NOTE, ConundrumCompileTarget::Markdown);
    assert!(md.contains("| trial | speed (m/s) |"), "{}", md);
    assert!(md.contains("| 2 | 4.1 |"), "{}", md);
}

#[test]
fn empty_table_says_why() {
    let html = compile("<Table>\n</Table>\n", ConundrumCompileTarget::Html);
    assert!(html.contains("has no rows"), "{}", html);
}
