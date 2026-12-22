use conundrum_lang::lang::runtime::run_conundrum::{ParseConundrumOptions, run_conundrum};

/// Their examples were marked `jsx`, which the highlighter can't load, instead of `tsx`.
#[test]
fn docs_that_used_jsx_show_highlighted_code() {
    for name in ["Toc", "Quote", "Tab", "Tabs"] {
        for request in [format!("{name}?"), format!("{name}??")] {
            let html = run_conundrum(ParseConundrumOptions { content: format!("{request}\n"),
                                                             trusted: true,
                                                             ..Default::default() }).unwrap_or_else(|e| panic!("{request}: {e:?}"))
                                                                                    .content;
            assert!(html.contains("<pre") && html.contains("<span style=\"color:"), "{request}: {html}");
        }
    }
}
