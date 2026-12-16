//! Presentations through the whole pipeline, for each compile target.

use std::{sync::mpsc, thread, time::Duration};

use crate::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::{ConundrumCompileTarget, ConundrumModifier},
    },
    output::{parsing_result::mdx_parsing_result::MdxParsingResult, text::ansi},
};

fn render(content: &str, target: ConundrumCompileTarget, modifiers: Vec<ConundrumModifier>) -> MdxParsingResult {
    let content = content.to_string();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let options = ParseConundrumOptions { content,
                                              modifiers,
                                              target,
                                              trusted: true,
                                              ..Default::default() };
        let _ = sender.send(run_conundrum(options));
    });
    receiver.recv_timeout(Duration::from_secs(20)).expect("The render hung").expect("Renders")
}

fn html(content: &str) -> MdxParsingResult {
    render(content, ConundrumCompileTarget::Html, vec![])
}

fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

const TAGGED: &str = "Before\n\n<CDRMXPresentation>\n<CDRMXSlide center>\n# Title\n</CDRMXSlide>\n<CDRMXSlide duration={5}>\n## Point\n\nSome text\n</CDRMXSlide>\n</CDRMXPresentation>\n\nAfter\n";

#[test]
fn a_tagged_presentation_renders_inline_with_its_slides() {
    let result = html(TAGGED);
    let out = &result.content;
    assert_eq!(count(out, "<cdrmx-presentation"), 1, "{out}");
    assert_eq!(count(out, "<cdrmx-slide "), 2, "{out}");
    assert!(out.contains("data-slide-count=\"2\""), "{out}");
    assert!(out.contains("data-slide-index=\"1\""), "{out}");
    assert!(out.contains("data-center"), "{out}");
    assert!(out.contains("data-duration=\"5\""), "{out}");
    assert!(!out.contains("data-presentation-mode"), "{out}");
    assert!(out.contains("Before") && out.contains("After"), "{out}");
    let presentation = result.presentation.expect("A note with a presentation reports it");
    assert!(!presentation.presentation_mode);
    assert_eq!(presentation.slide_lines, vec![3, 6]);
}

#[test]
fn a_presentation_without_slide_tags_splits_at_rules() {
    let out = html("<CDRMXPresentation>\n# One\n\n---\n\n# Two\n</CDRMXPresentation>\n").content;
    assert_eq!(count(&out, "<cdrmx-slide "), 2, "{out}");
}

#[test]
fn presentation_mode_from_front_matter_splits_the_note() {
    let result = html("---\ntitle: Talk\npresentationMode: true\n---\n\n# One\n\n---\n\n# Two\n\n---\n\n# Three\n");
    assert_eq!(count(&result.content, "<cdrmx-slide "), 3, "{}", result.content);
    assert!(result.content.contains("data-presentation-mode"), "{}", result.content);
    let presentation = result.presentation.expect("A presentation");
    assert!(presentation.presentation_mode);
    assert_eq!(presentation.slide_lines, vec![5, 9, 13]);
}

#[test]
fn the_presentation_mode_modifier_works_like_a_cdrmx_file() {
    let result = render("# One\n---\n# Two\n", ConundrumCompileTarget::Html, vec![ConundrumModifier::PresentationMode]);
    assert_eq!(count(&result.content, "<cdrmx-slide "), 2, "{}", result.content);
    assert!(result.presentation.is_some_and(|p| p.presentation_mode));
}

#[test]
fn presentation_mode_shows_only_the_presentation() {
    let source = format!("---\npresentationMode: true\n---\n{}", TAGGED);
    let result = html(&source);
    assert!(!result.content.contains("Before"), "{}", result.content);
    assert!(!result.content.contains("After"), "{}", result.content);
    assert!(result.warnings.iter().any(|w| w.msg == "Presentation mode shows one presentation"),
            "{:?}",
            result.warnings);
}

#[test]
fn notes_without_presentations_report_none() {
    assert!(html("# Just a note\n\n---\n\nText\n").presentation.is_none());
}

#[test]
fn a_lone_slide_is_a_presentation_of_one() {
    let out = html("<CDRMXSlide>\n# Alone\n</CDRMXSlide>\n").content;
    assert_eq!(count(&out, "<cdrmx-presentation"), 1, "{out}");
    assert!(out.contains("data-slide-count=\"1\""), "{out}");
}

#[test]
fn content_outside_slides_is_a_warning() {
    let result = html("<CDRMXPresentation>\nStray\n<CDRMXSlide>\n# One\n</CDRMXSlide>\n</CDRMXPresentation>\n");
    assert!(result.warnings.iter().any(|w| w.msg == "Content outside a slide"), "{:?}\n{}", result.warnings, result.content);
}

#[test]
fn markdown_separates_slides_with_rules() {
    let out = render(TAGGED, ConundrumCompileTarget::Markdown, vec![]).content;
    assert!(out.contains("# Title"), "{out}");
    assert!(out.contains("---"), "{out}");
    assert!(!out.contains("CDRMX"), "{out}");
    assert!(!out.contains('╭'), "Markdown output has no boxes: {out}");
}

#[test]
fn plain_text_has_each_slide() {
    let out = render(TAGGED, ConundrumCompileTarget::PlainText, vec![]).content;
    assert!(out.contains("Title") && out.contains("Some text"), "{out}");
    assert!(!out.contains("CDRMX"), "{out}");
}

#[test]
fn the_terminal_boxes_each_slide() {
    let out = ansi::strip(&render(TAGGED, ConundrumCompileTarget::Terminal, vec![]).content);
    assert_eq!(count(&out, "╭"), 2, "{out}");
    assert_eq!(count(&out, "╰"), 2, "{out}");
    assert!(out.contains("Slide 1 of 2") && out.contains("Slide 2 of 2"), "{out}");
    assert!(out.contains("Title") && out.contains("Some text"), "{out}");
}

#[test]
fn a_slide_right_under_text_is_still_a_slide() {
    let result = html("<CDRMXPresentation>\n<CDRMXSlide>\n# One\n</CDRMXSlide>\nNot a slide\n<CDRMXSlide>\n# Two\n</CDRMXSlide>\n</CDRMXPresentation>\n");
    assert_eq!(count(&result.content, "<cdrmx-presentation"), 1, "{}", result.content);
    assert_eq!(count(&result.content, "<cdrmx-slide "), 2, "{}", result.content);
    assert!(result.warnings.iter().any(|w| w.msg == "Content outside a slide"), "{:?}", result.warnings);
}

#[test]
fn a_rule_right_under_text_still_splits_slides() {
    let out = html("<CDRMXPresentation>\n# One\n\nSome text\n---\n# Two\n</CDRMXPresentation>\n").content;
    assert_eq!(count(&out, "<cdrmx-slide "), 2, "{out}");
}

#[test]
fn presentation_mode_finds_a_presentation_right_under_text() {
    let result =
        html("---\npresentationMode: true\n---\nIntro\n<CDRMXPresentation>\n# One\n---\n# Two\n</CDRMXPresentation>\n");
    assert_eq!(count(&result.content, "<cdrmx-slide "), 2, "{}", result.content);
    assert!(!result.content.contains("Intro"), "{}", result.content);
}
