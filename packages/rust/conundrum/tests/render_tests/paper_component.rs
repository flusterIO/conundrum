//! `<Paper>` compiles to an image of a page in the host's asset library (`docs/provider_api.md`).

use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::parsing_result::mdx_parsing_result::MdxParsingResult,
};

/// Options for a note in a host with an asset library, in light mode.
fn options(content: &str) -> ParseConundrumOptions {
    let mut options = ParseConundrumOptions { note_id: Some("note-1".to_string()),
                                              content: content.to_string(),
                                              trusted: true,
                                              ..Default::default() };
    options.ui_params.asset_base_url = Some("fluster-asset://".to_string());
    options.ui_params.dark_mode = false;
    options
}

fn compile(options: ParseConundrumOptions) -> MdxParsingResult {
    run_conundrum(options).expect("Compiles")
}

fn html(content: &str) -> String {
    compile(options(content)).content
}

#[test]
fn shows_the_first_page_of_the_current_note() {
    let html = html("<Paper />\n");
    assert!(html.contains("src=\"fluster-asset://paper/note-1/1?appearance=light\""), "{}", html);
    assert!(html.contains("alt=\"Paper, page 1\""), "{}", html);
    assert!(html.contains("cdrm-image"), "{}", html);
    // Nothing to show around it, so no figure.
    assert!(!html.contains("cdrm-image-figure"), "{}", html);
}

#[test]
fn shows_a_page_of_another_note() {
    let html = html("<Paper note=\"free body\" page={3} />\n");
    assert!(html.contains("src=\"fluster-asset://paper/free%20body/3?appearance=light\""), "{}", html);
}

#[test]
fn follows_dark_mode() {
    let mut options = options("<Paper />\n");
    options.ui_params.dark_mode = true;
    let html = compile(options).content;
    assert!(html.contains("/note-1/1?appearance=dark\""), "{}", html);
}

#[test]
fn a_note_compiled_without_an_id_uses_its_front_matter() {
    let mut options = options("---\nid: ramps\n---\n\n<Paper />\n");
    options.note_id = None;
    let html = compile(options).content;
    assert!(html.contains("fluster-asset://paper/ramps/1?"), "{}", html);
}

#[test]
fn title_and_caption_are_optional() {
    let both = html("<Paper title=\"Ramp < 30\" caption=\"The **forces**\" />\n");
    assert!(both.contains("cdrm-image-title"), "{}", both);
    assert!(both.contains("cdrm-image-caption"), "{}", both);
    assert!(!both.contains("Ramp < 30"), "The title is escaped: {}", both);
    assert!(both.contains("forces</"), "The caption is Conundrum: {}", both);

    let title = html("<Paper title=\"Ramp\" />\n");
    assert!(title.contains("cdrm-image-title") && !title.contains("cdrm-image-caption"), "{}", title);
    assert!(title.contains("alt=\"Ramp\""), "{}", title);

    let caption = html("<Paper caption=\"Forces\" />\n");
    assert!(caption.contains("cdrm-image-caption") && !caption.contains("cdrm-image-title"), "{}", caption);
}

#[test]
fn takes_sizable_properties_like_an_image() {
    let classes = |html: &str| {
        let start = html.find("class=\"cdrm-image").expect("an image") + 7;
        html[start..start + html[start..].find('"').unwrap()].to_string()
    };
    let sizable = "maxWidth=\"small\" border rounded=\"medium\"";
    let paper = html(&format!("<Paper {sizable} />\n"));
    let image = html(&format!("<Image src=\"a\" {sizable} />\n"));
    assert_eq!(classes(&paper), classes(&image));
    assert_ne!(classes(&paper), classes(&html("<Paper />\n")));
}

#[test]
fn covers_its_space_like_an_image() {
    for caption in ["", "caption=\"Forces\""] {
        let cover = html(&format!("<Paper cover {caption} />\n"));
        assert!(cover.contains("object-cover") && !cover.contains("object-contain"), "{}", cover);
        assert!(!html(&format!("<Paper {caption} />\n")).contains("object-cover"));
    }
}

#[test]
fn a_page_is_a_whole_number_from_one() {
    for page in ["{0}", "{-1}", "{1.5}", "\"2\""] {
        let result = run_conundrum(options(&format!("<Paper page={page} />\n")));
        let shown = result.map(|r| r.content).unwrap_or_default();
        assert!(!shown.contains("fluster-asset://paper/"), "{}: {}", page, shown);
    }
}

#[test]
fn says_why_without_an_asset_library_or_a_note() {
    let mut no_library = options("<Paper title=\"Ramp\" />\n");
    no_library.ui_params.asset_base_url = None;
    let mut no_note = options("<Paper title=\"Ramp\" />\n");
    no_note.note_id = None;
    for options in [no_library, no_note] {
        let result = compile(options);
        assert!(!result.content.contains("<img"), "{}", result.content);
        assert!(result.content.contains("Ramp"), "{}", result.content);
        assert!(result.warnings.iter().any(|w| w.msg == "Paper"), "{:?}", result.warnings);
    }
}

#[test]
fn other_formats_have_no_host_urls() {
    for target in [ConundrumCompileTarget::Markdown, ConundrumCompileTarget::PlainText] {
        let mut options = options("<Paper page={2} caption=\"Forces\" />\n");
        options.target = target;
        let text = compile(options).content;
        assert!(text.contains("Paper, page 2") && text.contains("Forces"), "{}", text);
        assert!(!text.contains("fluster-asset"), "{}", text);
    }
}
