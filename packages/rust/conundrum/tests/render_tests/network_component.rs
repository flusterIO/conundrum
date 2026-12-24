//! `<Network>` compiles to `<cdrm-network>` with a URL for the host (`docs/provider_api.md`).

use conundrum_lang::lang::{
    lib::ui::components::academic::plotting::themeing::plot_theme_choices::network_theme_json,
    runtime::run_conundrum::{ParseConundrumOptions, run_conundrum},
};

fn html(content: &str) -> String {
    compile(content).expect("Compiles")
}

fn compile(content: &str) -> Option<String> {
    compile_as(Some("note-1"), content)
}

fn compile_as(note_id: Option<&str>, content: &str) -> Option<String> {
    let mut options = ParseConundrumOptions { note_id: note_id.map(str::to_string),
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

#[test]
fn shows_every_note_without_an_origin() {
    for props in ["strategy={\"all\"}", "strategy=\"all\""] {
        // The current note doesn't matter, so it works in a note without an id too.
        for note_id in [Some("note-1"), None] {
            let html = compile_as(note_id, &format!("<Network {} />\n", props)).expect("Compiles");
            assert!(html.contains("href=\"fluster-asset://network/\""), "{}: {}", props, html);
            assert!(html.contains("strategies=\"all\""), "{}: {}", props, html);
        }
    }
}

#[test]
fn emphasizes_a_named_origin_among_every_note() {
    let html = html("<Network origin=\"free body\" strategy=\"all\" />\n");
    assert!(html.contains("href=\"fluster-asset://network/free%20body\""), "{}", html);
    assert!(html.contains("strategies=\"all\""), "{}", html);
}

#[test]
fn all_is_not_allowed_in_an_array() {
    for props in ["strategy={[\"all\"]}", "strategy={[\"link\", \"all\"]}"] {
        let html = compile(&format!("<Network {} />\n", props)).unwrap_or_default();
        assert!(!html.contains("<cdrm-network"), "{}: {}", props, html);
    }
}

/// What a host's own network page gets is what a note's `<Network>` gets.
#[test]
fn themes_match_the_ones_a_host_asks_for() {
    for (props, light, dark) in [("theme=\"#f00\"", "#f00", "#f00"),
                                 ("lightTheme=\"nord\" darkTheme=\"#0ea5e9\"", "nord", "#0ea5e9"),
                                 ("", "conundrum", "conundrum")]
    {
        let html = html(&format!("<Network {} />\n", props)).replace("&#34;", "\"").replace("&quot;", "\"");
        let theme = network_theme_json(light.to_string(), dark.to_string());
        assert!(html.contains(&theme), "{}: {} isn't in {}", props, theme, html);
    }
}
