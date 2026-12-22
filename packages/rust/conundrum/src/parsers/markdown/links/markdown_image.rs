use std::sync::Arc;

use winnow::{error::ErrMode, stream::Stream};

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{component_trait::ConundrumComponent, media::image::image::Image},
            ui_types::children::Children,
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                ui_params::is_library_asset_reference,
            },
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::parsing_result::asset_reference_result::AssetType,
    parsers::{
        conundrum::logic::{object::object::ConundrumObject, string::conundrum_string::ConundrumString},
        markdown::links::bracketed_text::{closing_bracket, starts_with_blank_line},
        react::{
            conundrum_component::ConundrumComponentType, react_component_self_closing::ReactComponentSelfClosingResult,
        },
    },
};

/// What sits between an image's parentheses.
#[derive(Debug, PartialEq)]
struct ImageDestination {
    src: String,
    title: Option<String>,
    /// The length of the source.
    length: usize,
}

/// Skips spaces and up to one line break.
fn skip_space(source: &str) -> Option<&str> {
    let rest = source.trim_start_matches([' ', '\t', '\r', '\n']);
    let skipped = &source[..source.len() - rest.len()];
    (skipped.matches('\n').count() <= 1).then_some(rest)
}

/// Removes the backslash from escaped punctuation.
fn unescape(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(next) if c == '\\' && next.is_ascii_punctuation() => {
                out.push(*next);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// The index of the first character `ends` accepts that isn't escaped.
fn find_unescaped(source: &str, mut ends: impl FnMut(char) -> bool) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in source.char_indices() {
        if escaped && c.is_ascii_punctuation() {
            escaped = false;
            continue;
        }
        if ends(c) {
            return Some(i);
        }
        escaped = c == '\\';
    }
    None
}

/// Reads the `src` that `source` starts with, and returns it with what follows it.
fn read_src(source: &str) -> Option<(&str, &str)> {
    if let Some(inner) = source.strip_prefix('<') {
        // `<a name with spaces.png>`
        let end = find_unescaped(inner, |c| matches!(c, '<' | '>' | '\n'))?;
        let rest = inner[end..].strip_prefix('>')?;
        return Some((&inner[..end], rest));
    }
    let mut depth = 0usize;
    let end = find_unescaped(source, |c| match c {
                  '(' => {
                      depth += 1;
                      false
                  }
                  ')' if depth > 0 => {
                      depth -= 1;
                      false
                  }
                  _ => c == ')' || c == ' ' || c.is_ascii_control(),
              })?;
    (depth == 0).then_some((&source[..end], &source[end..]))
}

/// Reads the `"title"`, `'title'` or `(title)` that `source` starts with, and returns it with what
/// follows it.
fn read_title(source: &str) -> Option<(&str, &str)> {
    let opening = source.chars().next()?;
    let closing = match opening {
        '"' | '\'' => opening,
        '(' => ')',
        _ => return None,
    };
    let inner = &source[1..];
    let end = find_unescaped(inner, |c| c == closing || c == opening)?;
    let rest = inner[end..].strip_prefix(closing)?;
    let title = &inner[..end];
    let has_blank_line = title.match_indices('\n').any(|(i, _)| starts_with_blank_line(&title[i + 1..]));
    (!has_blank_line).then_some((title, rest))
}

/// Parses `(src)` or `(src "title")`.
fn image_destination(source: &str) -> Option<ImageDestination> {
    let (src, after_src) = read_src(skip_space(source.strip_prefix('(')?)?)?;
    let mut rest = skip_space(after_src)?;
    let mut title = None;
    if !rest.starts_with(')') {
        // A title needs a space before it.
        if rest.len() == after_src.len() {
            return None;
        }
        let (text, after_title) = read_title(rest)?;
        title = Some(unescape(text));
        rest = skip_space(after_title)?;
    }
    let rest = rest.strip_prefix(')')?;
    Some(ImageDestination { src: unescape(src).replace("&amp;", "&"),
                            title,
                            length: source.len() - rest.len() })
}

/// The text of `elements` without their formatting, for the `alt` attribute. Their own plain text
/// output won't do: what's nested in them renders for the page being compiled.
fn text_of(elements: &[ParsedElement], state: &ArcState) -> String {
    elements.iter()
            .map(|element| match element {
                ParsedElement::Text(t) | ParsedElement::EscapedStr(t) => t.clone(),
                ParsedElement::BoldText(t) => text_of(&t.children.0, state),
                ParsedElement::ItalicText(t) => text_of(&t.children.0, state),
                ParsedElement::BoldAndItalicText(t) => text_of(&t.children.0, state),
                ParsedElement::StrikeThroughText(t) => text_of(&t.children.0, state),
                ParsedElement::MarkdownLink(l) => text_of(&l.children().0, state),
                ParsedElement::InlineCode(c) => c.content.clone(),
                ParsedElement::InlineMath(m) => m.body.0.clone(),
                other => other.to_plain_text(Arc::clone(state)).unwrap_or_default(),
            })
            .collect()
}

/// The parts of the image `source` starts with: its alt text as written, and its destination, whose
/// `length` is the whole image's.
fn read_image(source: &str) -> Option<(&str, ImageDestination)> {
    let brackets = source.strip_prefix('!')?;
    let end = closing_bracket(brackets, true)?;
    let mut destination = image_destination(&brackets[end + 1..])?;
    // The `!` and the brackets.
    destination.length += end + 2;
    Some((&brackets[1..end], destination))
}

fn not_an_image() -> ErrMode<ConundrumErrorVariant> {
    ErrMode::Backtrack(ConundrumErrorVariant::InternalParserError(ConundrumError::from_message(
        "Not a markdown image.",
    )))
}

/// Parses `![alt](src)` or `![alt](src "title")` with CommonMark's syntax, into the element that
/// `<Image src="src" alt="alt" />` parses into. There's only one kind of image after this. The title
/// is the image's own, shown above it.
pub fn markdown_image<'a>(input: &mut ConundrumInput<'a>) -> ConundrumModalResult<ParsedElement> {
    let source: &'a str = input.input;
    let (alt, destination) = read_image(source).ok_or_else(not_an_image)?;
    let alt = if alt.is_empty() {
        String::new()
    } else {
        text_of(&Children::inline_from_with_state(alt, Arc::clone(&input.state))?.0, &input.state)
    };
    let full_text = input.input.next_slice(destination.length).to_string();

    let mut image = Image::from(ConundrumObject::default());
    image.src = ConundrumString(destination.src);
    image.alt = Some(ConundrumString(alt));
    image.title = destination.title.map(ConundrumString);

    let mut state = input.state.write_arc();
    image.id = state.dom.new_id();
    if is_library_asset_reference(&image.src.0) {
        state.data.add_asset(AssetType::Image, &image.src.0);
    }
    state.data.append_embeddable_component(&Image::get_component_id().to_component_key());
    drop(state);

    Ok(ParsedElement::ReactComponentSelfClosing(ReactComponentSelfClosingResult { full_text,
                                                                                  component:
                                                                                      ConundrumComponentType::Image(image) }))
}

/// An image with a paragraph to itself. Like an `<Image />` there, it isn't wrapped in a `<p>`.
pub fn lone_markdown_image(input: &mut ConundrumInput) -> ConundrumModalResult<ParsedElement> {
    let (_, destination) = read_image(input.input).ok_or_else(not_an_image)?;
    let rest = input.input[destination.length..].trim_start_matches([' ', '\t', '\r']);
    let is_alone = match rest.strip_prefix('\n') {
        Some(next) => next.trim().is_empty() || starts_with_blank_line(next),
        None => rest.is_empty(),
    };
    if is_alone { markdown_image(input) } else { Err(not_an_image()) }
}

#[cfg(test)]
mod tests {
    use crate::testing::wrap_test_content::wrap_test_conundrum_content;

    use super::*;

    fn parse(source: &str) -> Image {
        let mut wrapped = wrap_test_conundrum_content(source);
        match markdown_image(&mut wrapped).expect("Parses the image.") {
            ParsedElement::ReactComponentSelfClosing(ReactComponentSelfClosingResult {
                component: ConundrumComponentType::Image(image),
                ..
            }) => image,
            other => panic!("Expected an image, got {other:?}"),
        }
    }

    fn src(source: &str) -> String {
        parse(source).src.0
    }

    fn alt(source: &str) -> String {
        parse(source).alt.expect("Has alt text").0
    }

    fn title(source: &str) -> Option<String> {
        parse(source).title.map(|title| title.0)
    }

    #[test]
    fn reads_the_parts() {
        let source = "![My alt](https://example.com/a.png \"My title\")";
        assert_eq!(src(source), "https://example.com/a.png");
        assert_eq!(alt(source), "My alt");
        assert_eq!(title(source).as_deref(), Some("My title"));
        assert_eq!(alt("![](a.png)"), "");
        assert_eq!(title("![a](b.png)"), None);
        assert_eq!(title("![a](b.png 'c')").as_deref(), Some("c"));
        assert_eq!(title("![a](b.png (c))").as_deref(), Some("c"));
    }

    #[test]
    fn stops_after_the_image() {
        let mut wrapped = wrap_test_conundrum_content("![a](b.png) after");
        markdown_image(&mut wrapped).expect("Parses the image.");
        assert_eq!(wrapped.input, " after");
    }

    #[test]
    fn alt_text_loses_its_formatting() {
        assert_eq!(alt("![foo *bar*](a.png)"), "foo bar");
        assert_eq!(alt("![foo **bar _baz_**](a.png)"), "foo bar baz");
        assert_eq!(alt("![foo [bar](/url)](/url2)"), "foo bar");
        assert_eq!(alt("![foo ![bar](/url)](/url2)"), "foo bar");
        assert_eq!(alt("![1. Plot](a.png)"), "1. Plot");
    }

    #[test]
    fn a_src_may_have_parentheses_escapes_and_spaces() {
        assert_eq!(src("![a](b_(c).png)"), "b_(c).png");
        assert_eq!(src(r"![a](b\).png)"), "b).png");
        assert_eq!(src("![a](<my image.png>)"), "my image.png");
        assert_eq!(src("![a](  b.png\n  \"c\"  )"), "b.png");
        assert_eq!(src("![a](https://example.com/?a=1&amp;b=2)"), "https://example.com/?a=1&b=2");
    }

    #[test]
    fn leaves_input_alone_when_it_is_not_an_image() {
        for source in ["![a] (b.png)", "![a](my image.png)", "![a](b.png \"c)", "![a](<b.png>\"c\")", "![a", "!a",
                       "![a\n\nb](c.png)"]
        {
            let mut wrapped = wrap_test_conundrum_content(source);
            assert!(markdown_image(&mut wrapped).is_err(), "{source} isn't an image");
            assert_eq!(wrapped.input, source);
        }
    }

    #[test]
    fn library_images_are_recorded() {
        let mut wrapped = wrap_test_conundrum_content("![a](diagram)");
        markdown_image(&mut wrapped).expect("Parses the image.");
        assert!(wrapped.state.read_arc().data.assets.iter().any(|asset| asset.id == "diagram"));

        let mut wrapped = wrap_test_conundrum_content("![a](https://example.com/a.png)");
        markdown_image(&mut wrapped).expect("Parses the image.");
        assert!(wrapped.state.read_arc().data.assets.is_empty());
    }

    #[test]
    fn knows_when_an_image_is_alone() {
        for (source, alone) in [("![a](b)", true), ("![a](b)  \n\nText", true), ("![a](b)\n", true),
                                ("![a](b) text", false), ("![a](b)\ntext", false)]
        {
            let mut wrapped = wrap_test_conundrum_content(source);
            assert_eq!(lone_markdown_image(&mut wrapped).is_ok(), alone, "{source}");
        }
    }
}
