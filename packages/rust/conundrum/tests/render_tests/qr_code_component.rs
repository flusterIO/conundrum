//! `<QRCode>` compiles to an `<img>` that is sized like an `Image`, but doesn't open.

use base64::{Engine, engine::general_purpose::STANDARD};
use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::parsing_result::mdx_parsing_result::MdxParsingResult,
};
use qrcode::{QrCode, render::svg};

fn options(content: &str) -> ParseConundrumOptions {
    ParseConundrumOptions { note_id: Some("note-1".to_string()),
                            content: content.to_string(),
                            trusted: true,
                            ..Default::default() }
}

fn compile(content: &str) -> MdxParsingResult {
    run_conundrum(options(content)).expect("Compiles")
}

fn html(content: &str) -> String {
    compile(content).content
}

fn text(content: &str, target: ConundrumCompileTarget) -> String {
    let mut options = options(content);
    options.target = target;
    run_conundrum(options).expect("Compiles").content.trim().to_string()
}

/// The SVG in the first QR code.
fn svg_of(html: &str) -> String {
    let prefix = "src=\"data:image/svg+xml;base64,";
    let start = html.find(prefix).unwrap_or_else(|| panic!("No QR code: {html}")) + prefix.len();
    let end = start + html[start..].find('"').unwrap();
    String::from_utf8(STANDARD.decode(&html[start..end]).expect("Is base64")).expect("Is text")
}

/// The classes of the first picture, without the QR code's own name.
fn classes(html: &str) -> Vec<String> {
    let start = html.find("class=\"cdrm-image ").unwrap_or_else(|| panic!("No picture: {html}")) + 7;
    let end = start + html[start..].find('"').unwrap();
    html[start..end].split_whitespace().filter(|c| *c != "cdrm-qr-code").map(str::to_string).collect()
}

#[test]
fn shows_the_value_as_a_qr_code() {
    for value in ["https://flusterapp.com/?a=1&b=2", "WIFI:T:WPA;S:Lab;P:a b;;", "Schrödinger 猫 🐈"] {
        let expected = QrCode::new(value).unwrap().render::<svg::Color>().min_dimensions(256, 256).build();
        assert_eq!(svg_of(&html(&format!("<QRCode value=\"{value}\" />\n"))), expected, "{}", value);
    }
}

#[test]
fn does_not_open_when_clicked() {
    let html = html("<QRCode value=\"a\" />\n");
    assert!(html.contains("cdrm-qr-code") && !html.contains("<cdrm-image"), "{}", html);
}

#[test]
fn is_sized_and_placed_like_an_image() {
    for properties in ["",
                       "width=\"small\"",
                       "width=\"full\"",
                       "height=\"medium\"",
                       "maxWidth=\"large\"",
                       "maxHeight=\"small\"",
                       "sidebar right",
                       "sidebar left width=\"small\"",
                       "right",
                       "centerSelf",
                       "inline",
                       "border rounded=\"medium\" shadow=\"large\"",
                       "margin=\"small\" paddingX=\"large\"",
                       "cdrmxWidth=\"small\" cdrmxHeight=\"large\""]
    {
        let code = html(&format!("<QRCode value=\"a\" {properties} />\n"));
        let image = html(&format!("<Image src=\"https://example.com/a.png\" {properties} />\n"));
        assert_eq!(classes(&code), classes(&image), "{}", properties);
    }
}

#[test]
fn can_be_in_a_line_of_text() {
    for properties in ["", "inline width=\"none\""] {
        // With a second paragraph: a note that is one paragraph is shown without its `<p>`.
        let html = html(&format!("Scan <QRCode value=\"a\" {properties} /> now.\n\nNext.\n"));
        let (start, end) = (html.find("<p>Scan").expect("Has a paragraph"), html.find("now.</p>").expect("Has its end"));
        assert!(html[start..end].contains("cdrm-qr-code") && !html[start..end].contains("</p>"), "{}", html);
    }
}

#[test]
fn is_described_for_screen_readers() {
    assert!(html("<QRCode value=\"hello\" />\n").contains("alt=\"QR code: hello\""));
    let described = html("<QRCode value=\"hello\" alt=\"A greeting\" />\n");
    assert!(described.contains("alt=\"A greeting\""), "{}", described);
    let escaped = html("<QRCode value=\"<script>\" />\n");
    assert!(!escaped.contains("<script>"), "{}", escaped);
}

#[test]
fn says_why_there_is_no_code() {
    let too_long = format!("<QRCode value=\"{}\" />\n", "a".repeat(3000));
    for content in ["<QRCode />\n", "<QRCode value=\"\" />\n", too_long.as_str()] {
        let result = compile(content);
        assert!(!result.content.contains("<img"), "{}", result.content);
        assert!(result.warnings.iter().any(|w| w.msg == "QRCode"), "{:?}", result.warnings);
    }
}

#[test]
fn long_text_still_fits() {
    // More than fits with medium error correction (2,331 bytes).
    assert!(svg_of(&html(&format!("<QRCode value=\"{}\" />\n", "a".repeat(2900)))).contains("<svg"));
}

#[test]
fn other_formats_have_the_text() {
    let markdown = |value: &str| text(&format!("<QRCode value=\"{value}\" />\n"), ConundrumCompileTarget::Markdown);
    assert_eq!(markdown("https://flusterapp.com"), "<https://flusterapp.com>");
    assert_eq!(markdown("a *b* c"), "`a *b* c`");
    assert_eq!(markdown("a `b` c"), "`` a `b` c ``");
    assert_eq!(text("<QRCode value=\"hello\" />\n", ConundrumCompileTarget::PlainText), "hello");
}
