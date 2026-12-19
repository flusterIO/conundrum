use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::ConundrumCompileTarget,
};

fn render(content: &str, target: ConundrumCompileTarget) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target,
                                          ..Default::default() }).expect("Renders without throwing an error.")
                                                                 .content
}

#[tokio::test]
pub async fn renders_searchable_icon_documentation() {
    for command in ["Icon?", "Icon??"] {
        let html = render(command, ConundrumCompileTarget::Html);
        assert!(html.contains("window.conundrum.onIconDocsInputChange(event)"), "{}: {}", command, html);
        assert!(html.contains("id=\"icon-docs-content\""), "{}: {}", command, html);
        assert!(html.contains("'icon-name'"), "{}: {}", command, html);
    }
}

#[tokio::test]
pub async fn admonition_uses_its_icon() {
    let rocket = lucide_icons::Icon::Rocket.unicode();
    let with_icon = r#"<Admonition title="Title" icon="rocket">
Body
</Admonition>"#;
    assert!(render(with_icon, ConundrumCompileTarget::Html).contains(rocket));
    // Without an icon, or with one that doesn't exist, it's the icon of the emphasis.
    for content in [with_icon.replace(" icon=\"rocket\"", ""), with_icon.replace("rocket", "not-an-icon")] {
        assert!(!render(&content, ConundrumCompileTarget::Html).contains(rocket));
    }
}
