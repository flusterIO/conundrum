//! Every kind of `[text](target)` link renders as a real `<a href>` (which hosts and pages
//! without JavaScript follow) inside its own web component.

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

/// `source` renders as `element` around a link to `href`.
fn assert_link(source: &str, element: &str, href: &str) {
    let out = html(source);
    assert!(out.contains(&format!("<{element}><a href=\"{href}\"")), "{source} -> {out}");
    assert!(out.contains(&format!(">my link</a></{element}>")), "{source} -> {out}");
}

#[test]
fn each_kind_of_link_has_its_own_element() {
    assert_link("[my link](https://example.com)", "cdrm-link", "https://example.com");
    assert_link("[my link](id:xyz)", "cdrm-link-by-dom-id", "#xyz");
    assert_link("[my link](slide:intro)", "cdrmx-slide-link", "#intro");
    assert_link("[my link](audio:xyz@0:30)", "cdrm-audio-link", "audio:xyz@0:30");
    assert_link("[my link](video:xyz@0:30)", "cdrm-video-link", "video:xyz@0:30");
}

/// Note links have no `href`; their click handler tells the host which note to open.
#[test]
fn note_links_call_the_click_handler() {
    let out = html("[**my** link](note:xyz)");
    assert!(out.contains("<cdrm-note-link><a data-note-id-referencing=\"xyz\" role=\"button\" onclick=\"window.conundrum.handleNoteLinkClick(event)\""), "{out}");
    assert!(!out.contains("&#60;") && !out.contains("&lt;"), "formatting is not escaped: {out}");

    let out = html("[my link](note:xyz#myDomId)");
    assert!(out.contains("data-note-id-referencing=\"xyz\" data-dom-id=\"myDomId\""), "{out}");
}

#[test]
fn zero_padded_times_are_still_timestamps() {
    assert_link("[my link](audio:xyz@12:05)", "cdrm-audio-link", "audio:xyz@12:05");
    assert_link("[my link](audio:xyz@1:02:03)", "cdrm-audio-link", "audio:xyz@1:02:03");
}

#[test]
fn dom_ids_may_hold_hyphens_and_underscores() {
    assert_link("[my link](id:h-my_heading-2)", "cdrm-link-by-dom-id", "#h-my_heading-2");
}

#[test]
fn a_video_link_still_seeks_the_embedded_video() {
    let out = html("[my link](video:titration@1:20)");
    assert!(out.contains("onclick=\"const v=document.querySelector('[data-cdrm-video=&quot;titration&quot;] video');"), "{out}");
    assert!(out.contains("v.currentTime=80;"), "{out}");
}

#[test]
fn a_url_cannot_break_out_of_its_attribute() {
    let out = html("[my link](x\"onmouseover=y)");
    assert!(!out.contains("x\"onmouseover"), "{out}");
}

#[test]
fn link_text_is_still_compiled() {
    let out = html("[**bold** $x$](https://example.com)");
    assert!(out.contains("katex"), "{out}");
    assert!(!out.contains("**bold**"), "{out}");
}

#[test]
fn markdown_output_keeps_the_link_as_written() {
    for link in ["[a](https://example.com)", "[a](note:xyz#myDomId)", "[a](audio:xyz@0:30)", "[a](video:xyz)"] {
        let out = compile(link, ConundrumCompileTarget::Markdown);
        assert!(out.contains(link), "{link} -> {out}");
    }
}
