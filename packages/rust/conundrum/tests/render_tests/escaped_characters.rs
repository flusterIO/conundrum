//! `\\$` and friends, which show the character instead of starting math, emphasis and so on.

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::ConundrumCompileTarget,
};

fn compile(content: &str, target: ConundrumCompileTarget) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target,
                                          ..Default::default() }).unwrap()
                                                                 .content
}

#[test]
fn an_escaped_character_stays_in_its_paragraph() {
    for (note, html) in [("I paid \\$5 today and \\$6 before.\n\nNext.", "<p>I paid $5 today and $6 before.</p><p>Next.</p>"),
                         ("\\$5 is the price.\n\nNext.", "<p>$5 is the price.</p><p>Next.</p>"),
                         ("Not \\*bold\\* **bold**.\n\nNext.", "<p>Not *bold* <span class=\"font-bold\">bold</span>.</p>"),
                         ("The end\\$\n\nNext.", "<p>The end$</p><p>Next.</p>")]
    {
        let shown = compile(note, ConundrumCompileTarget::Html);
        assert!(shown.contains(html), "{note}: {shown}");
    }
    assert_eq!(compile("I paid \\$5 today.", ConundrumCompileTarget::Markdown).trim(), "I paid $5 today.");
}

#[test]
fn an_escaped_marker_does_not_start_a_block() {
    let shown = compile("\\# Not a heading\n\n\\- Not a list\n\n\\> Not a quote", ConundrumCompileTarget::Html);
    for text in ["# Not a heading", "- Not a list", "> Not a quote"] {
        assert!(shown.contains(&format!("<p>{text}</p>")), "{text}: {shown}");
    }
}
