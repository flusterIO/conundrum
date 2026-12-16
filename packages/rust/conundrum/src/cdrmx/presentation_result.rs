use serde::{Deserialize, Serialize};
use typeshare::typeshare;

/// What a host needs to show a note's presentation: whether the note is shown as one, and where
/// each slide starts, so an editor can show the slide under its cursor.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CDRMXPresentationResult {
    /// True when the note is a presentation: a `.cdrmx` file, or front matter with
    /// `presentationMode: true`. Show it in the presentation view instead of the preview.
    pub presentation_mode: bool,
    /// The zero based line, in the whole source with its front matter, each slide of the note's
    /// first presentation starts at.
    pub slide_lines: Vec<u32>,
}

impl CDRMXPresentationResult {
    /// The zero based index of the slide that holds `line`: the last slide starting at or before
    /// it, or the first slide for a line above them all.
    pub fn slide_index_at_line(&self, line: u32) -> u32 {
        self.slide_lines.iter().rposition(|l| *l <= line).unwrap_or(0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_slide_under_a_line() {
        let result = CDRMXPresentationResult { presentation_mode: true,
                                               slide_lines: vec![3, 8, 12] };
        assert_eq!(result.slide_index_at_line(0), 0);
        assert_eq!(result.slide_index_at_line(8), 1);
        assert_eq!(result.slide_index_at_line(11), 1);
        assert_eq!(result.slide_index_at_line(40), 2);
    }
}
