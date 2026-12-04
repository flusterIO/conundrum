//! The text compile targets: Markdown, plain text and the terminal.

use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    testing::get_test_content::get_test_content,
};

fn compile(content: &str, target: ConundrumCompileTarget) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
}

const SAMPLE: &str = r#"# Title

Some **bold** text and a [link](https://example.com).

## Section

- one
- two
    - nested

1. first
2. second

- [x] done
- [ ] todo

| Name | Value |
| :--- | ---: |
| a | 1 |

> quoted

---
"#;

#[test]
fn markdown_keeps_markdown_syntax() {
    let md = compile(SAMPLE, ConundrumCompileTarget::Markdown);
    println!("{}", md);
    assert!(md.starts_with("# Title\n"), "Headings keep their depth");
    assert!(md.contains("\n## Section\n"));
    assert!(md.contains("**bold**"));
    assert!(md.contains("[link](https://example.com)"));
    assert!(md.contains("- one\n- two"));
    assert!(md.contains("1. first\n2. second"));
    assert!(md.contains("- [x] done"));
    assert!(md.contains("| Name | Value |\n| :--- | ---: |\n| a | 1 |"));
    assert!(md.contains("> quoted"));
    assert!(!md.contains("<div") && !md.contains("<p>"), "No HTML: {}", md);
}

#[test]
fn plain_text_has_no_markup() {
    let text = compile(SAMPLE, ConundrumCompileTarget::PlainText);
    println!("{}", text);
    assert!(text.contains("Title"));
    assert!(text.contains("link"));
    assert!(!text.contains('<'), "No HTML: {}", text);
}

#[test]
fn terminal_is_styled_text() {
    let out = compile(SAMPLE, ConundrumCompileTarget::Terminal);
    println!("{}", out);
    assert!(out.contains("\x1b["), "Uses ANSI styles");
    assert!(out.contains('┌'), "Draws tables with box characters");
    assert!(!out.contains("<div") && !out.contains("<p>"), "No HTML");
}

/// Every element and component in the full test note compiles to each text target without
/// panicking or falling back to HTML.
#[test]
fn full_note_compiles_to_every_text_target() {
    let content = get_test_content("full_test.mdx");
    for target in [ConundrumCompileTarget::Markdown, ConundrumCompileTarget::PlainText, ConundrumCompileTarget::Terminal] {
        let out = compile(&content, target.clone());
        assert!(!out.trim().is_empty(), "{} output is empty", target);
        assert!(!out.contains("<div"), "{} output contains HTML", target);
    }
}
