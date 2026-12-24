//! What the LaTeX target leaves for [`super::project`] to settle: `\cdrmcite{6b6579}`. The arguments
//! are in hexadecimal, so nothing in a note can end one early, and a note can't write a marker itself
//! because its backslashes are escaped.

pub const TITLE: &str = "title";
pub const NOTE_TEXT: &str = "notetext";
/// Kind, reference, name and [`Placement`].
pub const PICTURE: &str = "picture";
pub const CODE: &str = "code";
/// Code inside another command's argument or a table, where LaTeX can't read it verbatim.
pub const CODE_BOX: &str = "codebox";
pub const CITE: &str = "cite";
pub const NOTE: &str = "note";
/// A footnote's number alone, where LaTeX would lose its text. [`NOTES`] follows, with the text.
pub const NOTE_MARK: &str = "notemark";
pub const NOTES: &str = "notes";

/// How a picture sits on the page.
pub const FIGURE: &str = "figure";
/// One of several in a figure.
pub const SMALL_FIGURE: &str = "small figure";
pub const INLINE: &str = "inline";
pub const EMOJI: &str = "emoji";
pub const QR_CODE: &str = "qr code";

/// The kind of a picture Conundrum draws itself. Its reference is Typst markup.
pub const DRAWING: &str = "drawing";

pub fn write(name: &str, arguments: &[&str]) -> String {
    let arguments: String = arguments.iter().map(|a| format!("{{{}}}", encode(a))).collect();
    format!("\\cdrm{name}{arguments}")
}

fn encode(text: &str) -> String {
    text.bytes().map(|b| format!("{b:02x}")).collect()
}

fn decode(hex: &str) -> Option<String> {
    let bytes = hex.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    let digit = |b: u8| (b as char).to_digit(16);
    let decoded = bytes.chunks(2).map(|pair| Some((digit(pair[0])? * 16 + digit(pair[1])?) as u8)).collect::<Option<Vec<u8>>>()?;
    String::from_utf8(decoded).ok()
}

/// Replaces every marker with what `settle` makes of its name and arguments. `settle` also gets what's
/// written so far, to join on to it.
pub fn replace(source: &str, mut settle: impl FnMut(&str, &[String], &mut String)) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("\\cdrm") {
        out.push_str(&rest[..start]);
        rest = &rest[start + 5..];
        let name_end = rest.find(|c: char| !c.is_ascii_lowercase()).unwrap_or(rest.len());
        let name = &rest[..name_end];
        rest = &rest[name_end..];
        let mut arguments = Vec::new();
        while let Some(inner) = rest.strip_prefix('{') {
            let Some(end) = inner.find('}') else { break };
            let Some(argument) = decode(&inner[..end]) else { break };
            arguments.push(argument);
            rest = &inner[end + 1..];
        }
        settle(name, &arguments, &mut out);
    }
    out.push_str(rest);
    out
}

/// The arguments of every marker with this name.
pub fn all(source: &str, name: &str) -> Vec<Vec<String>> {
    let mut found = Vec::new();
    replace(source, |n, arguments, _| {
        if n == name {
            found.push(arguments.to_vec());
        }
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_survive_any_argument() {
        let odd = "}{\\cdrmcite{ünï\n";
        let source = format!("a{}b{}", write(CITE, &[odd]), write(PICTURE, &["image", "", "x"]));
        assert_eq!(all(&source, CITE), [[odd.to_string()]]);
        assert_eq!(all(&source, PICTURE), [["image", "", "x"].map(String::from)]);
        let out = replace(&source, |name, arguments, out| out.push_str(&format!("<{name} {}>", arguments.len())));
        assert_eq!(out, "a<cite 1>b<picture 3>");
    }
}
