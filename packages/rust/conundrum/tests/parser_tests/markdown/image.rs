use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    testing::test_result::TestResult,
};

fn compile(content: &str) -> TestResult {
    let res = run_conundrum(ParseConundrumOptions { note_id: None,
                                                    content: content.to_string(),
                                                    hide_components: Vec::new(),
                                                    modifiers: Vec::new(),
                                                    target: ConundrumCompileTarget::Html,
                                                    ..Default::default() }).expect("Compiles");
    TestResult(res)
}

#[tokio::test]
async fn images_render_wherever_text_does() {
    for content in ["![a](https://example.com/a.png)",
                    "Before ![a](https://example.com/a.png) after.",
                    "# A heading ![a](https://example.com/a.png)",
                    "- An item ![a](https://example.com/a.png)",
                    "**bold ![a](https://example.com/a.png)**",
                    "| One |\n|:----|\n| ![a](https://example.com/a.png) |"]
    {
        let res = compile(content);
        assert_eq!(res.count_css_query("cdrm-image img.cdrm-image[alt='a']"), 1, "{content}");
        assert_eq!(res.count_css_query("cdrm-link"), 0, "{content}");
    }
}

/// The page for `content`, without the DOM ids, which differ between images.
fn html_without_ids(content: &str) -> String {
    let html = compile(content).0.content;
    let mut parts = html.split("id=\"");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        out.push_str(part.split_once('"').map(|(_, rest)| rest).unwrap_or_default());
    }
    out
}

#[tokio::test]
async fn markdown_and_the_image_component_are_the_same() {
    for src in ["https://example.com/a.png", "diagram"] {
        assert_eq!(html_without_ids(&format!("![My alt]({src})")),
                   html_without_ids(&format!("<Image src=\"{src}\" alt=\"My alt\" />")));
    }
}

#[tokio::test]
async fn a_captioned_image_is_one_component() {
    let res = compile("<Image src=\"https://example.com/a.png\" caption=\"Words\" />");
    assert_eq!(res.count_css_query("cdrm-image"), 1);
    assert_eq!(res.count_css_query("cdrm-image.cdrm-image-figure > .cdrm-image-caption"), 1);
}

#[tokio::test]
async fn a_link_may_hold_an_image() {
    let res = compile("[![a](https://example.com/a.png)](https://example.com)");
    assert_eq!(res.count_css_query("a[href='https://example.com'] img[src='https://example.com/a.png']"), 1);
}

#[tokio::test]
async fn an_escaped_image_is_a_link() {
    let res = compile(r"\![a](https://example.com/a.png)");
    assert_eq!(res.count_css_query("img"), 0);
    assert_eq!(res.count_css_query("cdrm-link"), 1);
}

#[tokio::test]
async fn image_syntax_in_code_stays_text() {
    assert_eq!(compile("Write `![a](https://example.com/a.png)`.").count_css_query("img"), 0);
}
