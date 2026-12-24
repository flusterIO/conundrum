//! `<Image>` with a list as its `src` compiles to a carousel.

use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    testing::test_result::TestResult,
};

fn options(content: &str, target: ConundrumCompileTarget) -> ParseConundrumOptions {
    let mut options = ParseConundrumOptions { content: content.to_string(),
                                              target,
                                              trusted: true,
                                              ..Default::default() };
    options.ui_params.asset_base_url = Some("fluster-asset://".to_string());
    options
}

fn compile(content: &str) -> TestResult {
    TestResult(run_conundrum(options(content, ConundrumCompileTarget::Html)).expect("Compiles"))
}

/// Whether a note is refused, or compiles without a carousel and says why.
fn is_refused(content: &str) -> bool {
    match run_conundrum(options(content, ConundrumCompileTarget::Html)) {
        Ok(res) => !res.content.contains("<cdrm-image-carousel"),
        Err(_) => true,
    }
}

#[test]
fn a_list_is_a_carousel_in_order() {
    let res = compile("<Image src={[\"https://example.com/a.png\", \"my diagram\"]} alt={[\"A\", \"B\"]} />");
    assert_eq!(res.count_css_query("cdrm-image-carousel > img"), 2);
    assert_eq!(res.count_css_query("cdrm-image"), 0);
    assert_eq!(res.count_css_query("img[src='https://example.com/a.png'][alt='A'] + img[src='fluster-asset://image/my%20diagram'][alt='B']"),
               1,
               "{}", res.0.content);
    assert_eq!(res.count_css_query("[slot='caption']"), 0);
    assert_eq!(res.0.assets.len(), 1, "Only the one from the library");
}

#[test]
fn a_string_is_the_caption_of_every_picture() {
    let res = compile("<Image src={[\"a\", \"b\", \"c\"]} caption=\"All **three**\" />");
    assert_eq!(res.count_css_query("cdrm-image-carousel > [slot='caption']"), 1);
    assert!(res.0.content.contains("three"), "{}", res.0.content);
}

#[test]
fn a_list_of_captions_has_one_for_each_picture() {
    let res = compile("<Image src={[\"a\", \"b\"]} id=\"steps\" caption={[\"First\", \"Second $x$\"]} />");
    assert_eq!(res.count_css_query("cdrm-image-carousel#fig-steps > [slot='caption']"), 2);
    assert_eq!(res.count_css_query("[slot='caption'] .cdrm-figure-label"), 2);
    let (first, second) = (res.0.content.find("First"), res.0.content.find("Second"));
    assert!(first.is_some() && first < second, "{}", res.0.content);
}

#[test]
fn lists_have_to_match() {
    for content in ["<Image src={[\"a\", \"b\"]} caption={[\"Only one\"]} />",
                    "<Image src={[\"a\", \"b\"]} caption={[\"1\", \"2\", \"3\"]} />",
                    "<Image src={[\"a\", \"b\"]} alt={[\"Only one\"]} />",
                    "<Image src={[]} />",
                    "<Image src={[\"a\", 2]} />",
                    "<Image src={[\"a\", \"\"]} />"]
    {
        assert!(is_refused(content), "{content}");
    }
}

#[test]
fn a_list_of_one_is_an_ordinary_image() {
    let res = compile("<Image src={[\"https://example.com/a.png\"]} alt={[\"A\"]} caption={[\"Words\"]} />");
    assert_eq!(res.count_css_query("cdrm-image-carousel"), 0);
    assert_eq!(res.count_css_query("cdrm-image.cdrm-image-figure > img[alt='A']"), 1, "{}", res.0.content);
    assert!(res.0.content.contains("Words"), "{}", res.0.content);
}

#[test]
fn a_height_is_the_frames() {
    let html = compile("<Image src={[\"a\", \"b\"]} maxHeight=\"medium\" width=\"large\" cover />").0.content;
    assert!(html.contains("--cdrm-carousel-height:min(288px,90vh)"), "{html}");
    assert!(!html.contains("max-h-["), "{html}");
    assert!(html.contains("w-[432px]") && html.contains("data-cover"), "{html}");
}

#[test]
fn text_outputs_have_every_picture() {
    let markdown = |content: &str| run_conundrum(options(content, ConundrumCompileTarget::Markdown)).expect("Compiles").content;
    let shared = markdown("<Image src={[\"a.png\", \"b.png\"]} alt=\"Alt\" caption=\"Both\" />");
    assert!(shared.contains("![Alt](a.png)\n\n![Alt](b.png)\n\n_Both"), "{shared}");
    let own = markdown("<Image src={[\"a.png\", \"b.png\"]} caption={[\"One\", \"Two\"]} />");
    let positions: Vec<_> = ["(a.png)", "One", "(b.png)", "Two"].iter().map(|part| own.find(part)).collect();
    assert!(positions.iter().all(Option::is_some) && positions.is_sorted(), "{own}");
}
