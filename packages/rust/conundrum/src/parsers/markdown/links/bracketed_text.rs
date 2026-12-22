use winnow::{error::ErrMode, stream::Stream};

use crate::lang::runtime::{
    state::{
        conundrum_error::ConundrumError,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
    },
    traits::conundrum_input::ConundrumInput,
};

/// Parses `[text]`, and returns the text. As in CommonMark, brackets inside have to be balanced
/// (which is what lets a link hold an image), and ones that are escaped, or part of inline code or
/// math, don't count.
///
/// A link can't hold another link, so with `may_hold_links` false, text with a link in it fails
/// and leaves the inner link to be parsed by itself. An image's alt text can hold one.
pub fn bracketed_text<'a>(input: &mut ConundrumInput<'a>, may_hold_links: bool) -> ConundrumModalResult<&'a str> {
    let source: &'a str = input.input;
    let Some(end) = closing_bracket(source, may_hold_links) else {
        return Err(ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(
            ConundrumError::from_message("Not text in brackets."),
        )));
    };
    input.input.next_slice(end + 1);
    Ok(&source[1..end])
}

/// The index of the `]` matching the `[` that `source` starts with, in the same paragraph.
pub(crate) fn closing_bracket(source: &str, may_hold_links: bool) -> Option<usize> {
    // Everything compared below is ASCII, which never matches part of a longer character.
    let bytes = source[..paragraph_end(source)].as_bytes();
    if bytes.first() != Some(&b'[') {
        return None;
    }
    // One for each bracket still open: true for an image's.
    let mut open: Vec<bool> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'`' => i = code_end(bytes, i),
            b'$' => i = math_end(bytes, i).unwrap_or(i + 1),
            b'!' if bytes.get(i + 1) == Some(&b'[') => {
                open.push(true);
                i += 2;
            }
            b'[' => {
                open.push(false);
                i += 1;
            }
            b']' => {
                let is_image = open.pop()?;
                if open.is_empty() {
                    return Some(i);
                }
                if !may_hold_links && !is_image && bytes.get(i + 1) == Some(&b'(') {
                    return None;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// Where the first blank line starts, or the end.
fn paragraph_end(source: &str) -> usize {
    source.match_indices('\n')
          .map(|(i, _)| i)
          .find(|i| starts_with_blank_line(&source[i + 1..]))
          .unwrap_or(source.len())
}

/// True when nothing but spaces comes before the next line break.
pub(crate) fn starts_with_blank_line(source: &str) -> bool {
    source.trim_start_matches([' ', '\t', '\r']).starts_with('\n')
}

/// The end of the inline code whose backticks start at `start`, or of the backticks alone when
/// nothing closes them.
fn code_end(bytes: &[u8], start: usize) -> usize {
    let run = |from: usize| bytes[from..].iter().take_while(|b| **b == b'`').count();
    let ticks = run(start);
    let mut i = start + ticks;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let closing = run(i);
        i += closing;
        if closing == ticks {
            return i;
        }
    }
    start + ticks
}

/// The end of the `$math$` starting at `start`, or `None` when that `$` is only a dollar sign.
fn math_end(bytes: &[u8], start: usize) -> Option<usize> {
    let first = bytes.get(start + 1)?;
    if first.is_ascii_whitespace() || *first == b'$' {
        return None;
    }
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'$' => {
                let closes = !bytes[i - 1].is_ascii_whitespace()
                             && !bytes.get(i + 1).is_some_and(|b| b.is_ascii_digit());
                return closes.then_some(i + 1);
            }
            // The end of the brackets, as in `[costs 5$](…) or 6$`.
            b']' if bytes.get(i + 1) == Some(&b'(') => return None,
            b'\n' => return None,
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of the brackets `source` starts with, as a link's.
    fn link_text(source: &str) -> Option<&str> {
        closing_bracket(source, false).map(|end| &source[1..end])
    }

    #[test]
    fn brackets_inside_are_balanced() {
        assert_eq!(link_text("[a [b] c](u)"), Some("a [b] c"));
        assert_eq!(link_text("[![alt](img.png)](u)"), Some("![alt](img.png)"));
        assert_eq!(link_text("[a [b](u)"), None);
    }

    #[test]
    fn escapes_code_and_math_dont_count() {
        assert_eq!(link_text(r"[a \] b](u)"), Some(r"a \] b"));
        assert_eq!(link_text("[a `]` b](u)"), Some("a `]` b"));
        assert_eq!(link_text("[$[0, 1)$](u)"), Some("$[0, 1)$"));
        assert_eq!(link_text("[costs $5](u) and $6"), Some("costs $5"));
        assert_eq!(link_text("[costs 5$](u) and 6$"), Some("costs 5$"));
        assert_eq!(link_text("[é ] b"), Some("é "));
    }

    #[test]
    fn only_alt_text_may_hold_a_link() {
        assert_eq!(link_text("[a [b](c)](d)"), None);
        assert_eq!(closing_bracket("[a [b](c)](d)", true), Some(9));
    }

    #[test]
    fn stops_at_the_end_of_the_paragraph() {
        assert_eq!(link_text("[a\nb](u)"), Some("a\nb"));
        assert_eq!(link_text("[a\n \nb](u)"), None);
    }
}
