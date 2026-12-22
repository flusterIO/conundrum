//! `<Network>` compiles to `<cdrm-network>` with a URL for the host (`docs/provider_api.md`).

use conundrum_lang::lang::runtime::run_conundrum::{ParseConundrumOptions, run_conundrum};

fn html(content: &str) -> String {
    compile(content).expect("Compiles")
}

fn compile(content: &str) -> Option<String> {
    let mut options = ParseConundrumOptions { note_id: Some("note-1".to_string()),
                                              content: content.to_string(),
                                              trusted: true,
                                              ..Default::default() };
    options.ui_params.asset_base_url = Some("fluster-asset://".to_string());
    run_conundrum(options).ok().map(|result| result.content)
}

#[test]
fn defaults_to_the_current_notes_links() {
    let html = html("<Network />\n");
    assert!(html.contains("<cdrm-network"), "{}", html);
    assert!(html.contains("href=\"fluster-asset://network/note-1\""), "{}", html);
    assert!(html.contains("strategies=\"link\""), "{}", html);
}

#[test]
fn starts_with_the_whole_network_unless_zoomed() {
    for (props, zoom) in [("", "1"), (" zoom={2}", "2"), (" zoom={0.5}", "0.5"), (" zoom=\"1.5\"", "1.5")] {
        let html = html(&format!("<Network{} />\n", props));
        assert!(html.contains(&format!("zoom=\"{}\"", zoom)), "{}: {}", props, html);
    }
}

#[test]
fn explains_a_zoom_that_makes_no_sense() {
    for props in ["zoom={0}", "zoom={-2}", "zoom=\"close\""] {
        let html = compile(&format!("<Network {} />\n", props)).unwrap_or_default();
        assert!(!html.contains("<cdrm-network"), "{}: {}", props, html);
    }
}

#[test]
fn takes_an_origin_and_strategies() {
    let html = html("<Network origin=\"free body\" strategy={[\"bib-entry\", \"tag\", \"tag\"]} />\n");
    assert!(html.contains("href=\"fluster-asset://network/free%20body\""), "{}", html);
    assert!(html.contains("strategies=\"bib-entry tag\""), "{}", html);
}
