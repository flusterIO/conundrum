use crate::{
    lang::runtime::traits::conundrum_input::ArcState, parsers::conundrum::rhai::rhai_value_format::escape_html,
};

/// ## Figure captions
///
/// Images and plots with an `id` are numbered figures: their caption starts with `Figure n`, and
/// the `FigRef` component references them by that id, like `EqRef` does for equations.
///
/// Figures are registered while parsing ([`register_figure`]), so a `FigRef` can point at a
/// figure further down the note.
pub fn register_figure(state: &ArcState, id: Option<&str>) -> Option<u32> {
    let id = id.map(str::trim).filter(|id| !id.is_empty())?;
    Some(state.write_arc().data.register_figure(id))
}

/// The DOM id given to a numbered figure, so references can link to it. Prefixed so a figure's
/// id can't clash with a heading's.
pub fn figure_dom_id(id: &str) -> String {
    format!("fig-{}", id.trim())
}

/// `Figure n`, from a zero based index.
pub fn figure_label(index: u32) -> String {
    format!("Figure {}", index + 1)
}

/// The caption for HTML: the figure's number (if it has one) before the caption, which is
/// already HTML. `None` when there's neither.
pub fn figure_caption_html(index: Option<u32>, caption_html: Option<&str>) -> Option<String> {
    let caption = caption_html.map(str::trim).filter(|c| !c.is_empty());
    match (index, caption) {
        (Some(i), Some(c)) => {
            Some(format!(r#"<span class="cdrm-figure-label font-semibold">{}.</span> {}"#, figure_label(i), c))
        }
        (Some(i), None) => Some(format!(r#"<span class="cdrm-figure-label font-semibold">{}</span>"#, figure_label(i))),
        (None, Some(c)) => Some(c.to_string()),
        (None, None) => None,
    }
}

/// The caption as plain text or markdown: `Figure n. caption`, `Figure n`, or the caption.
pub fn figure_caption_text(index: Option<u32>, caption: Option<&str>, bold_label: bool) -> Option<String> {
    let caption = caption.map(str::trim).filter(|c| !c.is_empty());
    let label = |i: u32, dot: &str| {
        if bold_label {
            format!("**{}{}**", figure_label(i), dot)
        } else {
            format!("{}{}", figure_label(i), dot)
        }
    };
    match (index, caption) {
        (Some(i), Some(c)) => Some(format!("{} {}", label(i, "."), c)),
        (Some(i), None) => Some(label(i, "")),
        (None, Some(c)) => Some(c.to_string()),
        (None, None) => None,
    }
}

/// An attribute-safe version of a user's figure id.
pub fn figure_dom_id_attr(id: &str) -> String {
    escape_html(&figure_dom_id(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_captions() {
        assert_eq!(figure_caption_text(Some(1), Some("Growth"), false), Some("Figure 2. Growth".to_string()));
        assert_eq!(figure_caption_text(Some(0), None, true), Some("**Figure 1**".to_string()));
        assert_eq!(figure_caption_text(None, Some(" Plain "), false), Some("Plain".to_string()));
        assert_eq!(figure_caption_text(None, None, false), None);
    }
}
