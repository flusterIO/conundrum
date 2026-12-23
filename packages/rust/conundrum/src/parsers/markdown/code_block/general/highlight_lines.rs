use std::panic::{AssertUnwindSafe, catch_unwind};

use syntect::{
    Error,
    easy::HighlightLines,
    highlighting::{Highlighter, Style, Theme},
    parsing::{SyntaxReference, SyntaxSet},
    util::LinesWithEndings,
};

/// Colors `code`, giving the styled pieces of each line.
///
/// Some of the bundled languages have patterns the regex engine can't compile, and syntect panics
/// when it reaches one. JavaScript inside HTML is one of them, so an ordinary `<script>` would
/// otherwise take the whole note down. From the line where that happens, the code is shown in the
/// theme's plain text color.
///
/// The browser build can't catch a panic, so there it still fails.
pub fn highlight_lines<'a>(code: &'a str,
                           syntaxes: &SyntaxSet,
                           syntax: &SyntaxReference,
                           theme: &Theme)
                           -> Result<Vec<Vec<(Style, &'a str)>>, Error> {
    let plain = Highlighter::new(theme).get_default();
    let mut highlighter = Some(HighlightLines::new(syntax, theme));
    LinesWithEndings::from(code).map(|line| {
                                    if let Some(lines) = highlighter.as_mut() {
                                        match catch_unwind(AssertUnwindSafe(|| lines.highlight_line(line, syntaxes))) {
                                            Ok(styled) => return styled,
                                            // Its state may be half changed, so it isn't used again.
                                            Err(_) => highlighter = None,
                                        }
                                    }
                                    Ok(vec![(plain, line)])
                                })
                                .collect()
}
