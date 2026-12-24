//! Writing a note's text into LaTeX so it prints exactly as it was written.

use super::{
    marker,
    symbols::{Printed, continues_emoji, printed},
};

/// Text as LaTeX.
pub fn text(text: &str) -> String {
    write(text, true)
}

/// Text for `\texttt`, whose quotes and hyphens stay as they were typed.
pub fn code(text: &str) -> String {
    write(text, false)
}

fn write(text: &str, is_prose: bool) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut chars = text.chars().peekable();
    let mut previous: Option<char> = None;
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' | '}' | '$' | '&' | '%' | '#' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '^' => out.push_str("\\textasciicircum{}"),
            '~' => out.push_str("\\textasciitilde{}"),
            '`' => out.push_str("\\textasciigrave{}"),
            // After `\\` or `\item`, a bracket would start an option.
            '[' | ']' => out.push_str(&format!("{{{c}}}")),
            '"' if is_prose => out.push_str(if opens(previous, chars.peek()) { "``" } else { "''" }),
            '\'' if is_prose => {
                // At the start of a piece of text it follows something else, as in `*Noether*'s`.
                let starts_word = previous.is_some_and(|p| p.is_whitespace() || "([".contains(p))
                                  && chars.peek().is_some_and(|n| n.is_alphabetic());
                out.push(if starts_word { '`' } else { '\'' });
            }
            '"' => out.push_str("\\textquotedbl{}"),
            '\'' => out.push_str("\\textquotesingle{}"),
            // Pairs of these print as one character.
            '-' | '<' | '>' | ',' if previous == Some(c) => {
                out.push_str("{}");
                out.push(c);
            }
            c => match printed(c) {
                Printed::Itself => out.push(c),
                Printed::Nothing => {}
                Printed::Text(command) => out.push_str(command),
                Printed::Math(command) => out.push_str(&format!("\\ensuremath{{{command}}}")),
                Printed::Superscript(plain) => out.push_str(&format!("\\textsuperscript{{{plain}}}")),
                Printed::Subscript(plain) => out.push_str(&format!("\\textsubscript{{{plain}}}")),
                Printed::Emoji => {
                    let mut emoji = String::from(c);
                    // Flags are two letters, and `\u{200d}` joins on the next one.
                    let is_flag = |c: char| ('\u{1f1e6}'..='\u{1f1ff}').contains(&c);
                    while let Some(&next) = chars.peek() {
                        let last = emoji.chars().last().unwrap_or(c);
                        let joined = last == '\u{200d}' || (is_flag(next) && is_flag(c) && emoji.chars().count() == 1);
                        if !(continues_emoji(next) || joined) {
                            break;
                        }
                        emoji.push(next);
                        chars.next();
                    }
                    out.push_str(&marker::write(marker::PICTURE,
                                                &[marker::DRAWING, &typst_text(&emoji), &emoji, marker::EMOJI]));
                }
                Printed::OtherScript => out.push(c),
            },
        }
        previous = Some(c);
    }
    out
}

/// Whether a quote opens. With nothing before it, it does unless a word has just ended.
fn opens(previous: Option<char>, next: Option<&char>) -> bool {
    let before = previous.is_none_or(|p| p.is_whitespace() || "([{-–—'".contains(p));
    before && next.is_some_and(|n| !n.is_whitespace() && !".,;:!?)".contains(*n))
}

fn typst_text(emoji: &str) -> String {
    let codes: String = emoji.chars().map(|c| format!("\\u{{{:x}}}", c as u32)).collect();
    format!("#text(size: 20pt, top-edge: \"bounds\", bottom-edge: \"bounds\", \"{codes}\")")
}

/// An address, for `\href` and `\url`.
pub fn url(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for c in url.trim().chars() {
        match c {
            '%' | '#' | '&' | '_' | '$' => {
                out.push('\\');
                out.push(c);
            }
            '\\' | '{' | '}' | '^' | '~' | '`' | '"' | '<' | '>' | '|' | ' ' => out.push_str(&format!("\\%{:02X}", c as u32)),
            c if c.is_control() => {}
            c if c.is_ascii() => out.push(c),
            c => {
                let mut bytes = [0; 4];
                for byte in c.encode_utf8(&mut bytes).bytes() {
                    out.push_str(&format!("\\%{byte:02X}"));
                }
            }
        }
    }
    out
}

/// A name for `\label` and `\ref`, the same for the same id.
pub fn label(kind: &str, id: &str) -> String {
    let id: String = id.trim()
                       .chars()
                       .map(|c| if c.is_ascii_alphanumeric() || "-_.:".contains(c) { c.to_string() } else { format!("x{:x}", c as u32) })
                       .collect();
    format!("{kind}:{id}")
}

/// Markup for a command's argument or a table's cell, which can't hold paragraphs, floating figures or
/// verbatim code.
pub fn argument(markup: &str) -> String {
    let mut markup = markup.trim().replace("\\cdrmcode{", "\\cdrmcodebox{");
    markup = markup.replace("\\cdrmnotes{}", "").replace("\\cdrmnote{", "\\cdrmnotemark{");
    for (from, to) in [("\\begin{figure}[htbp]\n", ""),
                       ("\\end{figure}", ""),
                       ("\\begin{table}[htbp]\n", ""),
                       ("\\end{table}", ""),
                       ("  \\smallskip\n", ""),
                       ("\\centering\n", ""),
                       ("\\caption{", "{\\small "),
                       ("\\begin{center}\n", ""),
                       ("\\end{center}", "")]
    {
        markup = markup.replace(from, to);
    }
    let lines: Vec<&str> = markup.lines().filter(|line| !line.trim().is_empty()).collect();
    lines.join("\n").trim().to_string()
}

/// Markup inside a box of its own, such as a column: figures can't float out of it.
pub fn boxed(markup: &str) -> String {
    markup.trim().replace("\\begin{figure}[htbp]", "\\begin{figure}[H]").replace("\\begin{table}[htbp]", "\\begin{table}[H]")
}

/// The first command that would read or write files, or run something, on the computer of whoever
/// typesets this. Equations and sources are LaTeX already, and may come from someone else's note.
pub fn reaches_outside(latex: &str) -> Option<String> {
    const PARTS: [&str; 19] = ["input", "include", "openin", "openout", "read", "write", "immediate", "special", "lua", "csname", "catcode",
                               "scantokens", "explsyntax", "pdffile", "filecontents", "usepackage", "requirepackage", "documentclass", "shipout"];
    if latex.contains("^^") {
        return Some(String::from("^^"));
    }
    latex.split('\\').skip(1).find_map(|after| {
                                  let letters = |s: &str| s.chars().take_while(|c| c.is_ascii_alphabetic() || *c == '@').collect::<String>();
                                  let mut name = letters(after);
                                  if name == "begin" {
                                      name = letters(after["begin".len()..].trim_start().trim_start_matches('{'));
                                  }
                                  let lower = name.to_lowercase();
                                  PARTS.iter().any(|part| lower.contains(part)).then(|| format!("\\{name}"))
                              })
}

/// Whether markup is more than a run of text.
pub fn has_blocks(markup: &str) -> bool {
    let markup = markup.trim();
    markup.contains("\n\n") || markup.contains("\\begin{") || markup.contains("\\[") || markup.contains("\\cdrmcode{")
}

/// A command around a run of text. Around blocks, which most can't hold, the text stays as it is.
pub fn styled(command: &str, markup: &str) -> String {
    let inner = markup.trim();
    if inner.is_empty() {
        String::new()
    } else if !has_blocks(inner) {
        format!("\\{command}{{{inner}}}")
    } else {
        match command {
            "textbf" => format!("{{\\bfseries {inner}\\par}}"),
            "emph" => format!("{{\\itshape {inner}\\par}}"),
            _ => inner.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_prints_as_written() {
        assert_eq!(text("5% of $3 & a_b #1 {x} \\y ~ ^"),
                   "5\\% of \\$3 \\& a\\_b \\#1 \\{x\\} \\textbackslash{}y \\textasciitilde{} \\textasciicircum{}");
        assert_eq!(text("a -- b <<c>> [d]"), "a -{}- b <{}<c>{}> {[}d{]}");
        assert_eq!(text("x² ≤ α, H₂O, café"), "x\\textsuperscript{2} \\ensuremath{\\leq} \\ensuremath{\\alpha}, H\\textsubscript{2}O, café");
    }

    #[test]
    fn quotes_curl_the_right_way() {
        assert_eq!(text("\"Yes,\" she said (\"no\")"), "``Yes,'' she said (``no'')");
        assert_eq!(text("don't 'quote' me"), "don't `quote' me");
        assert_eq!(text("'s law"), "'s law");
        assert_eq!(text("\", he said"), "'', he said");
        assert_eq!(code("print(\"a\") -- 'b'"), "print(\\textquotedbl{}a\\textquotedbl{}) -{}- \\textquotesingle{}b\\textquotesingle{}");
    }

    #[test]
    fn an_emoji_is_one_picture() {
        for emoji in ["😀", "👩\u{200d}🔬", "👍\u{1f3fd}", "🇳🇴", "❤\u{fe0f}"] {
            let pictures = marker::all(&text(&format!("a {emoji} b")), marker::PICTURE);
            assert_eq!(pictures.len(), 1, "{emoji}");
            assert_eq!(pictures[0][2], emoji);
        }
        assert_eq!(marker::all(&text("🇳🇴🇸🇪 😀😀"), marker::PICTURE).len(), 4);
    }

    #[test]
    fn addresses_and_labels_are_safe() {
        assert_eq!(url("https://a.org/x_y?q=50%25&z#top"), "https://a.org/x\\_y?q=50\\%25\\&z\\#top");
        assert_eq!(url("https://a.org/a b}é"), "https://a.org/a\\%20b\\%7D\\%C3\\%A9");
        assert_eq!(label("sec", "a_b c%"), "sec:a_bx20cx25");
    }

    #[test]
    fn nothing_reaches_outside_the_paper() {
        for latex in ["\\input{/etc/passwd}", "x\\immediate\\write18{ls}", "\\begin{filecontents}{a}", "^^5cinput", "\\csname in\\endcsname", "\\@@input a", "\\directlua{}"] {
            assert!(reaches_outside(latex).is_some(), "{latex}");
        }
        for latex in ["\\frac{1}{2}", "x^{2}", "\\text{read and write}", "\\begin{aligned} a", "\\in put"] {
            assert_eq!(reaches_outside(latex), None, "{latex}");
        }
    }

    #[test]
    fn arguments_have_no_blocks() {
        assert_eq!(argument("a\n\n\\cdrmcode{6162}\n\nb"), "a\n\\cdrmcodebox{6162}\nb");
        assert_eq!(styled("textbf", " a "), "\\textbf{a}");
        assert_eq!(styled("uline", "a\n\nb"), "a\n\nb");
    }
}
