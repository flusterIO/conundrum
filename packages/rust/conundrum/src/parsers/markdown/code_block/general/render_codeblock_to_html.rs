use syntect::{
    Error,
    highlighting::Theme,
    html::{IncludeBackground, append_highlighted_html_for_styled_line, start_highlighted_html_snippet},
    parsing::{SyntaxReference, SyntaxSet},
};
use winnow::error::ErrMode;

use crate::{
    lang::runtime::state::{
        conundrum_error::ConundrumError,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
    },
    parsers::markdown::code_block::general::{
        general_codeblock::GeneralPresentationCodeBlock, highlight_lines::highlight_lines,
    },
};

pub struct RenderCodeToHtmlReq {
    pub code: GeneralPresentationCodeBlock,
}

/// syntect's `highlighted_html_for_string`, using [`highlight_lines`].
fn highlighted_html(code: &str, syntaxes: &SyntaxSet, syntax: &SyntaxReference, theme: &Theme) -> Result<String, Error> {
    let (mut html, background) = start_highlighted_html_snippet(theme);
    for line in highlight_lines(code, syntaxes, syntax, theme)? {
        append_highlighted_html_for_styled_line(&line, IncludeBackground::IfDifferent(background), &mut html)?;
    }
    html.push_str("</pre>\n");
    Ok(html)
}

/// Renders codeblocks to html using syntec.
/// The `lang` property must be a valid syntec name.
pub fn render_general_codeblock_to_html(req: RenderCodeToHtmlReq) -> ConundrumModalResult<String> {
    let data = req.code.assets.lock();
    let ss = data.get_syntax_set().map_err(|e| {
                                       eprintln!("Error: {:#?}", e);
                                       ErrMode::Cut(
            ConundrumErrorVariant::InternalParserError(ConundrumError::from_message("Highlighter Error"))
        )
                                   })?;

    // let ss = match req.code.inline {
    //     true => SyntaxSet::load_defaults_newlines(),
    //     false => SyntaxSet::load_defaults_nonewlines(),
    // };

    // Conundrum's own names, like `conundrum-ai`, have no syntax, and are shown as they're written.
    let syntax = ss.find_syntax_by_name(req.code.lang.to_string().as_str())
                   .unwrap_or_else(|| ss.find_syntax_plain_text());

    let theme = data.get_theme(req.code.theme.unwrap_or_default().to_string().as_str());

    let mut x = highlighted_html(req.code.content.as_str(), ss, syntax, theme).map_err(|e| {
        eprintln!("Error: {:#?}", e);
        ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details("Invalid syntax name", "Conundrum failed to parse a provided codeblock.")))
    })?;

    if req.code.inline {
        if let Some(start) = x.find("<pre") {
            x.replace_range(start..start + "<pre".len(), "<code class=\"not-prose text-sm px-1 py-0.5 rounded\" ");
        }
        if let Some(start) = x.rfind("</pre>") {
            x.replace_range(start..start + "</pre>".len(), "</code>");
        }
    }

    Ok(x)
}

#[cfg(test)]
mod tests {
    use crate::{
        lang::runtime::state::parse_state::ParseState,
        parsers::markdown::code_block::{
            supported_languages::SupportedCodeBlockSyntax, supported_themes::SupportedCodeBlockTheme,
        },
    };

    use super::*;

    #[test]
    fn renders_python_codeblock() {
        let test_content = r#"
@dataclass
class MyDataclass:
    y: Int = 2

    def __post_init__(self):
        print(self)
            "#;
        let assets = ParseState::default().highlight_assets;
        let res = render_general_codeblock_to_html(RenderCodeToHtmlReq { code: GeneralPresentationCodeBlock { content: test_content.to_string(), lang: SupportedCodeBlockSyntax::Python, theme: Some(SupportedCodeBlockTheme::SolarizedDark), inline: false, assets } }).expect("Successfully highlights a python codeblock.");

    }

    fn render(lang: SupportedCodeBlockSyntax, content: &str) -> String {
        let code = GeneralPresentationCodeBlock::new_with_new_assets(content.to_string(), lang, None, false);
        render_general_codeblock_to_html(RenderCodeToHtmlReq { code }).expect("Renders")
    }

    #[test]
    fn a_pattern_that_cannot_compile_leaves_the_rest_plain() {
        let shown = render(SupportedCodeBlockSyntax::HTML, "<p>before</p>\n<script>\nconst total = 1;\n</script>\n<p>after</p>\n");
        for text in ["before", "const total = 1;", "after"] {
            assert!(shown.contains(text), "{text}: {shown}");
        }
        let first = shown.lines().find(|l| l.contains("before")).unwrap();
        assert!(first.matches("<span").count() > 1, "lines before it keep their colors: {first}");
        for lang in [SupportedCodeBlockSyntax::PowerShell, SupportedCodeBlockSyntax::Vue_Component, SupportedCodeBlockSyntax::QML] {
            assert!(render(lang, "some = \"code\"\n").contains("code"));
        }
    }

    #[test]
    fn a_language_without_a_syntax_is_shown_plainly() {
        assert!(render(SupportedCodeBlockSyntax::ConundrumAi, "Summarize this\n").contains("Summarize this"));
    }
}
