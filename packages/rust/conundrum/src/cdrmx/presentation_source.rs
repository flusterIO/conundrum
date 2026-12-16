//! Reading a presentation's source as text: where its slides start, and splitting a presentation
//! written without tags (a `.cdrmx` file, or a note with `presentationMode: true`) into slides at
//! lines that are exactly `---`. Fenced code blocks are skipped, so a `---` inside one stays code.

/// The tag that wraps a presentation.
pub const PRESENTATION_TAG: &str = "CDRMXPresentation";

/// The tag that wraps one slide.
pub const SLIDE_TAG: &str = "CDRMXSlide";

/// One slide of a presentation written without tags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImplicitSlide<'a> {
    /// The slide's source, without the `---` lines around it.
    pub source: &'a str,
    /// The zero based line the slide starts at, counted in the text that was split.
    pub start_line: u32,
}

/// Tracks fenced code blocks (```` ``` ```` and `~~~`) line by line.
#[derive(Default)]
struct Fences {
    open: Option<(char, usize)>,
}

impl Fences {
    /// Reads one line, returning true when it's inside a fence or is one of the fence's lines.
    fn is_code(&mut self, line: &str) -> bool {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        let fence = if indent <= 3 { fence_of(trimmed) } else { None };
        match (self.open, fence) {
            (Some((c, n)), Some((fc, fn_))) if c == fc && fn_ >= n && trimmed[fn_..].trim().is_empty() => {
                self.open = None;
                true
            }
            (Some(_), _) => true,
            (None, Some(f)) => {
                self.open = Some(f);
                true
            }
            (None, None) => false,
        }
    }
}

/// The fence character and its length when `line` opens or closes a fence.
fn fence_of(line: &str) -> Option<(char, usize)> {
    let c = line.chars().next()?;
    if c != '`' && c != '~' {
        return None;
    }
    let n = line.chars().take_while(|x| *x == c).count();
    (n >= 3).then_some((c, n))
}

/// True for a line that separates two slides: exactly `---`, ignoring trailing white space.
fn is_slide_separator(line: &str) -> bool {
    line.trim_end() == "---"
}

/// True for a line that opens `tag`: `<CDRMXSlide`, then white space, `>` or `/`.
fn opens_tag(line: &str, tag: &str) -> bool {
    let Some(rest) = line.trim_start().strip_prefix('<').and_then(|l| l.strip_prefix(tag)) else {
        return false;
    };
    rest.is_empty() || rest.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/')
}

/// True for a line that closes `tag`.
fn closes_tag(line: &str, tag: &str) -> bool {
    line.contains(&format!("</{}", tag))
}

/// True when the source contains a `<CDRMXPresentation>` outside code blocks.
pub fn has_explicit_presentation(source: &str) -> bool {
    let mut fences = Fences::default();
    source.lines().any(|line| !fences.is_code(line) && opens_tag(line, PRESENTATION_TAG))
}

/// Splits a presentation written without tags into its slides, at lines that are exactly `---`.
/// Slides that hold only white space (a `---` at the very start or end) are left out.
pub fn split_implicit_slides(source: &str) -> Vec<ImplicitSlide<'_>> {
    let mut slides = Vec::new();
    let mut fences = Fences::default();
    let mut start_byte = 0;
    let mut start_line = 0;
    let mut offset = 0;
    for (idx, line) in source.split_inclusive('\n').enumerate() {
        let content = line.trim_end_matches(['\n', '\r']);
        if !fences.is_code(content) && is_slide_separator(content) {
            push_slide(&mut slides, &source[start_byte..offset], start_line);
            start_byte = offset + line.len();
            start_line = idx as u32 + 1;
        }
        offset += line.len();
    }
    push_slide(&mut slides, &source[start_byte..], start_line);
    slides
}

fn push_slide<'a>(slides: &mut Vec<ImplicitSlide<'a>>, source: &'a str, start_line: u32) {
    if !source.trim().is_empty() {
        slides.push(ImplicitSlide { source, start_line });
    }
}

/// The number of lines the front matter takes at the top of `source`, its `---` lines included;
/// zero without front matter.
pub fn front_matter_line_count(source: &str) -> u32 {
    let mut lines = source.lines();
    if !lines.next().is_some_and(|l| l.trim_end() == "---") {
        return 0;
    }
    for (idx, line) in lines.enumerate() {
        if line.trim_end() == "---" {
            return idx as u32 + 2;
        }
    }
    0
}

/// The zero based line each slide of the note's first presentation starts at, counted in the whole
/// source (front matter included), so an editor can show the slide under the cursor.
///
/// - A `<CDRMXPresentation>` with `<CDRMXSlide>` tags: the line of each `<CDRMXSlide`.
/// - A `<CDRMXPresentation>` without them: its first line, then the line after each `---`.
/// - No `<CDRMXPresentation>` and `presentation_mode`: the same, over the whole note.
///
/// Empty when the note isn't a presentation and has none.
pub fn slide_start_lines(source: &str, presentation_mode: bool) -> Vec<u32> {
    let skip = front_matter_line_count(source) as usize;
    let lines: Vec<&str> = source.lines().collect();
    if lines.len() <= skip {
        return Vec::new();
    }
    let body = &lines[skip..];

    // The first presentation's lines: (start, end) in `body`, both inclusive.
    let mut fences = Fences::default();
    let mut region: Option<(usize, usize)> = None;
    for (idx, line) in body.iter().enumerate() {
        if fences.is_code(line) {
            continue;
        }
        match region {
            None if opens_tag(line, PRESENTATION_TAG) => {
                region = Some((idx, body.len().saturating_sub(1)));
                if closes_tag(line, PRESENTATION_TAG) {
                    region = Some((idx, idx));
                    break;
                }
            }
            Some((start, _)) if closes_tag(line, PRESENTATION_TAG) => {
                region = Some((start, idx));
                break;
            }
            _ => {}
        }
    }

    let (start, end, explicit) = match region {
        Some((s, e)) => (s, e, true),
        None if presentation_mode => (0, body.len() - 1, false),
        None => return Vec::new(),
    };

    let mut fences = Fences::default();
    let mut slide_tags = Vec::new();
    let mut separators = Vec::new();
    for (idx, line) in body.iter().enumerate().take(end + 1).skip(start) {
        if fences.is_code(line) {
            continue;
        }
        if opens_tag(line, SLIDE_TAG) {
            slide_tags.push(idx);
        } else if is_slide_separator(line) {
            separators.push(idx);
        }
    }

    let starts: Vec<usize> = if !slide_tags.is_empty() {
        slide_tags
    } else {
        // Implicit slides: the first starts at the first line with content, the rest after each
        // `---`, leaving out slides with no content, like `split_implicit_slides`.
        let first = if explicit { start + 1 } else { start };
        let mut bounds = vec![first];
        bounds.extend(separators.iter().map(|s| s + 1));
        let last = if explicit { end } else { end + 1 };
        let mut starts = Vec::new();
        for (i, b) in bounds.iter().enumerate() {
            let stop = separators.get(i).copied().unwrap_or(last).min(last);
            let content = (*b..stop).find(|l| body.get(*l).is_some_and(|x| !x.trim().is_empty()));
            if let Some(line) = content {
                starts.push(if i == 0 && explicit { start } else { line });
            }
        }
        starts
    };
    starts.into_iter().map(|l| (l + skip) as u32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_separator_lines() {
        let slides = split_implicit_slides("# One\n\nHello\n---\n# Two\n---\n\n# Three\n");
        let sources: Vec<&str> = slides.iter().map(|s| s.source.trim()).collect();
        assert_eq!(sources, vec!["# One\n\nHello", "# Two", "# Three"]);
        assert_eq!(slides.iter().map(|s| s.start_line).collect::<Vec<_>>(), vec![0, 4, 6]);
    }

    #[test]
    fn leaves_out_empty_slides() {
        let slides = split_implicit_slides("---\n# One\n---\n\n---\n");
        assert_eq!(slides.len(), 1);
        assert_eq!(slides[0].source.trim(), "# One");
    }

    #[test]
    fn keeps_separators_inside_code_blocks() {
        let source = "# One\n```yaml\n---\nkey: 1\n```\n---\n# Two\n";
        let slides = split_implicit_slides(source);
        assert_eq!(slides.len(), 2);
        assert!(slides[0].source.contains("key: 1"));
    }

    #[test]
    fn only_exact_separators_split() {
        let slides = split_implicit_slides("# One\n----\n--- not one\n***\n");
        assert_eq!(slides.len(), 1);
    }

    #[test]
    fn finds_explicit_presentations_outside_code() {
        assert!(has_explicit_presentation("Intro\n<CDRMXPresentation>\n</CDRMXPresentation>"));
        assert!(!has_explicit_presentation("```\n<CDRMXPresentation>\n```"));
        assert!(!has_explicit_presentation("<CDRMXPresentationOther>"));
    }

    #[test]
    fn counts_front_matter_lines() {
        assert_eq!(front_matter_line_count("---\ntitle: A\n---\n# One"), 3);
        assert_eq!(front_matter_line_count("# One\n---\n"), 0);
    }

    #[test]
    fn slide_lines_of_an_implicit_presentation() {
        let source = "---\ntitle: A\n---\n# One\n---\n\n# Two\n";
        assert_eq!(slide_start_lines(source, true), vec![3, 6]);
        assert!(slide_start_lines(source, false).is_empty());
    }

    #[test]
    fn slide_lines_of_slide_tags() {
        let source = "Intro\n<CDRMXPresentation>\n<CDRMXSlide>\n# One\n</CDRMXSlide>\n<CDRMXSlide center>\n# Two\n</CDRMXSlide>\n</CDRMXPresentation>\n<CDRMXSlide>\n";
        assert_eq!(slide_start_lines(source, false), vec![2, 5]);
    }

    #[test]
    fn slide_lines_of_a_presentation_without_slide_tags() {
        let source = "<CDRMXPresentation>\n# One\n---\n# Two\n</CDRMXPresentation>\n";
        assert_eq!(slide_start_lines(source, false), vec![0, 3]);
    }
}
