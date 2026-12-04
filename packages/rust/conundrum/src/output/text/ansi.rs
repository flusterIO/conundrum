//! ANSI styling for the terminal target. Styles use their own "off" codes rather than a full
//! reset, so they nest: bold text inside a colored admonition keeps its color.
//!
//! Colors are the 16 base colors, so output follows the user's terminal theme (Ghostty etc.).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    Gray,
}

impl AnsiColor {
    fn code(&self) -> u8 {
        match self {
            AnsiColor::Red => 31,
            AnsiColor::Green => 32,
            AnsiColor::Yellow => 33,
            AnsiColor::Blue => 34,
            AnsiColor::Magenta => 35,
            AnsiColor::Cyan => 36,
            AnsiColor::Gray => 90,
        }
    }

    /// Colors for successive series in charts.
    pub const SERIES: [AnsiColor; 6] =
        [AnsiColor::Blue, AnsiColor::Red, AnsiColor::Green, AnsiColor::Yellow, AnsiColor::Magenta, AnsiColor::Cyan];
}

pub fn bold(s: &str) -> String {
    format!("\x1b[1m{}\x1b[22m", s)
}

pub fn dim(s: &str) -> String {
    format!("\x1b[2m{}\x1b[22m", s)
}

pub fn italic(s: &str) -> String {
    format!("\x1b[3m{}\x1b[23m", s)
}

pub fn underline(s: &str) -> String {
    format!("\x1b[4m{}\x1b[24m", s)
}

pub fn strike(s: &str) -> String {
    format!("\x1b[9m{}\x1b[29m", s)
}

pub fn inverse(s: &str) -> String {
    format!("\x1b[7m{}\x1b[27m", s)
}

pub fn fg(color: AnsiColor, s: &str) -> String {
    format!("\x1b[{}m{}\x1b[39m", color.code(), s)
}

/// A clickable link (OSC 8), supported by Ghostty, iTerm2, kitty, WezTerm and others. Terminals
/// without support show the text.
pub fn hyperlink(url: &str, text: &str) -> String {
    format!("\x1b]8;;{}\x1b\\{}\x1b]8;;\x1b\\", url, text)
}

/// Removes ANSI escape sequences (CSI and OSC), e.g. before measuring width.
pub fn strip(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            Some('[') => {
                chars.next();
                // CSI: parameters, then one final byte in @..~.
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') | Some('_') | Some('P') => {
                chars.next();
                // OSC, APC (kitty images) and DCS: end with BEL or ESC \.
                while let Some(c) = chars.next() {
                    if c == '\x07' {
                        break;
                    }
                    if c == '\x1b' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The visible width of a string, ignoring escape sequences.
pub fn visible_width(s: &str) -> usize {
    strip(s).chars().count()
}

/// A piece of styled text: an escape sequence, or one visible character.
enum Token<'a> {
    Escape(&'a str),
    Char(char),
}

fn tokens(s: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut iter = s.char_indices().peekable();
    while let Some((start, c)) = iter.next() {
        if c != '\x1b' {
            out.push(Token::Char(c));
            continue;
        }
        let mut end = start + 1;
        match iter.peek().map(|(_, c)| *c) {
            Some('[') => {
                iter.next();
                for (i, c) in iter.by_ref() {
                    end = i + c.len_utf8();
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') | Some('_') | Some('P') => {
                iter.next();
                while let Some((i, c)) = iter.next() {
                    end = i + c.len_utf8();
                    if c == '\x07' {
                        break;
                    }
                    if c == '\x1b' && iter.peek().map(|(_, c)| *c) == Some('\\') {
                        let (i, c) = iter.next().unwrap();
                        end = i + c.len_utf8();
                        break;
                    }
                }
            }
            _ => {}
        }
        out.push(Token::Escape(&s[start..end]));
    }
    out
}

/// The styles still open after some text: SGR codes, and an OSC 8 link's URL.
#[derive(Default, Clone)]
struct OpenStyles {
    codes: Vec<String>,
    link: Option<String>,
}

impl OpenStyles {
    fn apply(&mut self, escape: &str) {
        if let Some(params) = escape.strip_prefix("\x1b[").and_then(|e| e.strip_suffix('m')) {
            for p in params.split(';') {
                let closes: &[&str] = match p {
                    "" | "0" => {
                        self.codes.clear();
                        continue;
                    }
                    "22" => &["1", "2"],
                    "23" => &["3"],
                    "24" => &["4"],
                    "27" => &["7"],
                    "29" => &["9"],
                    "39" => &["30", "31", "32", "33", "34", "35", "36", "37", "90", "91", "92", "93", "94", "95",
                              "96", "97"],
                    _ => {
                        self.codes.push(p.to_string());
                        continue;
                    }
                };
                self.codes.retain(|c| !closes.contains(&c.as_str()));
            }
        } else if let Some(rest) = escape.strip_prefix("\x1b]8;") {
            let url = rest.split_once(';').map(|(_, u)| u).unwrap_or("");
            let url = url.trim_end_matches("\x1b\\").trim_end_matches('\x07');
            self.link = (!url.is_empty()).then(|| url.to_string());
        }
    }

    /// Re-opens the styles at the start of a line.
    fn open(&self) -> String {
        let mut s = String::new();
        if !self.codes.is_empty() {
            s += &format!("\x1b[{}m", self.codes.join(";"));
        }
        if let Some(url) = &self.link {
            s += &format!("\x1b]8;;{}\x1b\\", url);
        }
        s
    }

    /// Closes the styles at the end of a line, so they don't color what's drawn after it.
    fn close(&self) -> String {
        let mut s = String::new();
        if self.link.is_some() {
            s += "\x1b]8;;\x1b\\";
        }
        if !self.codes.is_empty() {
            s += "\x1b[0m";
        }
        s
    }
}

/// Wraps styled text to lines of at most `width` visible characters, breaking at spaces and
/// splitting words longer than a line. Each line is styled on its own: styles open at a break are
/// closed at the end of the line and opened again on the next, so the lines can be placed
/// anywhere (e.g. in table cells).
pub fn wrap(s: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines: Vec<Vec<Token>> = Vec::new();
    for paragraph in s.split('\n') {
        let mut line: Vec<Token> = Vec::new();
        let mut line_width = 0;
        let toks = tokens(paragraph);
        let words = toks.split(|t| matches!(t, Token::Char(' ')));
        for word in words {
            let word_width = word.iter().filter(|t| matches!(t, Token::Char(_))).count();
            if line_width > 0 && line_width + 1 + word_width <= width {
                line.push(Token::Char(' '));
                line_width += 1;
            } else if line_width > 0 {
                lines.push(std::mem::take(&mut line));
                line_width = 0;
            }
            for t in word {
                match t {
                    Token::Escape(e) => line.push(Token::Escape(e)),
                    Token::Char(c) => {
                        if line_width == width {
                            lines.push(std::mem::take(&mut line));
                            line_width = 0;
                        }
                        line.push(Token::Char(*c));
                        line_width += 1;
                    }
                }
            }
        }
        lines.push(line);
    }

    let mut styles = OpenStyles::default();
    lines.into_iter()
         .map(|line| {
             let mut out = styles.open();
             for t in line {
                 match t {
                     Token::Escape(e) => {
                         styles.apply(e);
                         out += e;
                     }
                     Token::Char(c) => out.push(c),
                 }
             }
             out += &styles.close();
             out
         })
         .collect()
}

/// Draws a bar down the left of a block: `▎` in `color`, then the text.
pub fn left_bar(text: &str, color: AnsiColor) -> String {
    let bar = fg(color, "▎");
    text.trim_matches('\n')
        .lines()
        .map(|line| format!("{} {}", bar, line))
        .collect::<Vec<String>>()
        .join("\n")
}

/// A horizontal rule of `width` characters.
pub fn rule(width: usize) -> String {
    dim(&"─".repeat(width))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_styles_and_links() {
        let styled = format!("{} {}", bold("a"), hyperlink("https://x.y", &fg(AnsiColor::Blue, "b")));
        assert_eq!(strip(&styled), "a b");
        assert_eq!(visible_width(&styled), 3);
        assert_eq!(strip("a\x1b_Gf=100;AAAA\x1b\\b"), "ab");
    }

    #[test]
    fn wraps_at_spaces_and_splits_long_words() {
        assert_eq!(wrap("the quick brown fox", 10), vec!["the quick", "brown fox"]);
        assert_eq!(wrap("abcdefghij kl", 4), vec!["abcd", "efgh", "ij", "kl"]);
        assert_eq!(wrap("", 4), vec![""]);
    }

    #[test]
    fn wrapped_lines_carry_their_styles() {
        let lines = wrap(&format!("a {}", bold("bb cc")), 4);
        assert_eq!(lines.iter().map(|l| strip(l)).collect::<Vec<_>>(), vec!["a bb", "cc"]);
        assert!(lines[0].ends_with("\x1b[0m"));
        assert!(lines[1].starts_with("\x1b[1m"));
        let link = wrap(&hyperlink("https://x.y", "aa bb"), 2);
        assert!(link[1].starts_with("\x1b]8;;https://x.y\x1b\\"));
    }
}
