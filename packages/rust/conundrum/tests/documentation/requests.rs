use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::general::component_constants::component_names::EmbeddableComponentName,
};
use strum::IntoEnumIterator;

fn render(content: &str) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target: ConundrumCompileTarget::Html,
                                          ..Default::default() }).unwrap_or_else(|e| panic!("{content}: {e:?}"))
                                                                 .content
}

/// Names with a digit in them used to be left as text.
#[tokio::test]
pub async fn names_with_digits_open_their_documentation() {
    let names: Vec<String> = EmbeddableComponentName::iter().map(|name| name.to_string())
                                                            .filter(|name| name.contains(|c: char| c.is_ascii_digit()))
                                                            .collect();
    assert!(names.contains(&"LinePlot3D".to_string()), "{names:?}");
    for name in names {
        for command in [format!("{name}?"), format!("{name}??")] {
            let html = render(&command);
            assert!(!html.contains(&format!("{command}</p>")), "{command} wasn't replaced by its documentation: {html}");
        }
    }
}
