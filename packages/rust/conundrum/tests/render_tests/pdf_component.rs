//! `<PDF>` compiles to an image of a page of a PDF in the host's asset library
//! (`docs/provider_api.md`).

use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::parsing_result::{asset_reference_result::AssetType, mdx_parsing_result::MdxParsingResult},
};

fn options(content: &str) -> ParseConundrumOptions {
    let mut options = ParseConundrumOptions { note_id: Some("note-1".to_string()),
                                              content: content.to_string(),
                                              trusted: true,
                                              ..Default::default() };
    options.ui_params.asset_base_url = Some("fluster-asset://".to_string());
    options
}

fn compile(options: ParseConundrumOptions) -> MdxParsingResult {
    run_conundrum(options).expect("Compiles")
}

fn html(content: &str) -> String {
    compile(options(content)).content
}

/// The classes of the first element whose classes start with `name`.
fn classes(html: &str, name: &str) -> Vec<String> {
    let start = html.find(&format!("class=\"{name} ")).unwrap_or_else(|| panic!("No {name}: {html}")) + 7;
    let end = start + html[start..].find('"').unwrap();
    html[start..end].split_whitespace().map(str::to_string).collect()
}

fn has(classes: &[String], class: &str) -> bool {
    classes.iter().any(|c| c == class)
}

#[test]
fn shows_a_page_as_an_image() {
    let html = html("<PDF id=\"einstein-1905\" page={3} />\n");
    assert!(html.contains("<cdrm-image"), "{}", html);
    assert!(html.contains("src=\"fluster-asset://pdf-image/einstein-1905/3\""), "{}", html);
    assert!(html.contains("alt=\"einstein-1905, page 3\""), "{}", html);
    assert!(!html.contains("cdrm-image-figure"), "Nothing to show around it: {}", html);
}

#[test]
fn shows_the_first_page_by_default() {
    assert!(html("<PDF id=\"a\" />\n").contains("fluster-asset://pdf-image/a/1\""));
}

#[test]
fn an_id_can_have_spaces_and_slashes() {
    let html = html("<PDF id=\" papers/on light \" page={2} />\n");
    assert!(html.contains("src=\"fluster-asset://pdf-image/papers/on%20light/2\""), "{}", html);
}

#[test]
fn looks_the_same_in_light_and_dark_mode() {
    let source = |dark: bool| {
        let mut options = options("<PDF id=\"a\" />\n");
        options.ui_params.dark_mode = dark;
        let html = compile(options).content;
        let start = html.find("src=\"").unwrap() + 5;
        html[start..start + html[start..].find('"').unwrap()].to_string()
    };
    assert_eq!(source(true), source(false));
}

#[test]
fn the_id_names_the_pdf_and_not_a_figure() {
    let html = html("<PDF id=\"a\" caption=\"The **postulates**\" />\n");
    assert!(html.contains("cdrm-image-caption") && html.contains("postulates</"), "{}", html);
    assert!(!html.contains("Figure 1") && !html.contains("fig-a"), "{}", html);
}

#[test]
fn a_title_describes_the_page_and_is_escaped() {
    let titled = html("<PDF id=\"a\" title=\"v < c\" />\n");
    assert!(titled.contains("cdrm-image-title") && !titled.contains("v < c"), "{}", titled);
    let described = html("<PDF id=\"a\" title=\"Light\" alt=\"A page of print\" />\n");
    assert!(described.contains("alt=\"A page of print\""), "{}", described);
}

#[test]
fn a_size_the_user_gives_replaces_the_default() {
    let plain = classes(&html("<PDF id=\"a\" />\n"), "cdrm-image");
    // A slide has its own default, so it has to know this one isn't the user's.
    assert!(has(&plain, "cdrm-default-height") && has(&plain, "w-auto"), "{:?}", plain);
    for size in ["maxHeight=\"small\"", "maxWidth=\"large\"", "width=\"large\"", "maxWidth=\"full\""] {
        let image = classes(&html(&format!("<PDF id=\"a\" {size} />\n")), "cdrm-image");
        assert!(!has(&image, "cdrm-default-height"), "{}: {:?}", size, image);
    }
}

#[test]
fn takes_the_properties_of_an_image() {
    let properties = "width=\"fit\" maxWidth=\"small\" border rounded=\"medium\" cover";
    let pdf = html(&format!("<PDF id=\"a\" {properties} />\n"));
    let image = html(&format!("<Image src=\"a\" {properties} />\n"));
    assert_eq!(classes(&pdf, "cdrm-image"), classes(&image, "cdrm-image"));
}

#[test]
fn a_page_is_a_whole_number_from_one() {
    for page in ["{0}", "{-1}", "{1.5}", "\"2\""] {
        let result = run_conundrum(options(&format!("<PDF id=\"a\" page={page} />\n")));
        let shown = result.map(|r| r.content).unwrap_or_default();
        assert!(!shown.contains("fluster-asset://pdf-image/"), "{}: {}", page, shown);
    }
}

#[test]
fn says_why_without_an_id_or_an_asset_library() {
    let mut no_library = options("<PDF id=\"a\" title=\"Light <3\" />\n");
    no_library.ui_params.asset_base_url = None;
    let no_id = options("<PDF title=\"Light <3\" page={2} />\n");
    let blank_id = options("<PDF id=\"  \" title=\"Light <3\" />\n");
    for options in [no_library, no_id, blank_id] {
        let result = compile(options);
        assert!(!result.content.contains("<img"), "{}", result.content);
        assert!(result.content.contains("Light &lt;3"), "{}", result.content);
        assert!(result.warnings.iter().any(|w| w.msg == "PDF"), "{:?}", result.warnings);
    }
}

#[test]
fn is_listed_once_among_the_notes_assets() {
    let result = compile(options("<PDF id=\"a\" page={1} />\n\n<PDF id=\"a\" page={2} />\n\n<PDF id=\"b\" />\n\n<PDF />\n"));
    let pdfs: Vec<&str> = result.assets.iter().filter(|a| a.asset_type == AssetType::Pdf).map(|a| a.id.as_str()).collect();
    assert_eq!(pdfs, ["a", "b"]);
}

#[test]
fn other_formats_have_no_host_urls() {
    for target in [ConundrumCompileTarget::Markdown, ConundrumCompileTarget::PlainText] {
        let mut options = options("<PDF id=\"a\" page={2} caption=\"Postulates\" />\n");
        options.target = target;
        let text = compile(options).content;
        assert!(text.contains("a, page 2") && text.contains("Postulates"), "{}", text);
        assert!(!text.contains("fluster-asset"), "{}", text);
    }
}
