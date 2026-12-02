use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumIter};

use crate::lang::lib::ui::ui_types::emphasis::emphasis_model::Emphasis;

/// The completion section a snippet is listed under, mirroring
/// `CompletionSections` in TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumIter)]
pub enum CompletionSection {
    #[serde(rename = "Components")]
    #[strum(to_string = "Components")]
    Components,
    #[serde(rename = "Math")]
    #[strum(to_string = "Math")]
    Math,
    #[serde(rename = "Markdown: Emoji")]
    #[strum(to_string = "Markdown: Emoji")]
    Emoji,
    #[serde(rename = "Markdown")]
    #[strum(to_string = "Markdown")]
    Markdown,
}

/// The completion type (its icon in editors), mirroring `SnippetDefaultType` in
/// TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumIter)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum SnippetType {
    Class,
    Constant,
    Enum,
    Function,
    Interface,
    Keyword,
    Method,
    Namespace,
    Property,
    Text,
    Type,
    Variable,
}

/// A snippet for a component.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentSnippet {
    pub label: String,
    /// The snippet in CodeMirror syntax: `#{name}` is a field with `name` as
    /// its placeholder, and `#{}` is where the cursor ends up.
    pub body: String,
    /// Shown next to the label in completion lists.
    pub detail: Option<String>,
    pub section: CompletionSection,
    pub snippet_type: SnippetType,
    /// Set when this snippet is the variant of another for one `Emphasis`.
    pub emphasis: Option<Emphasis>,
}

impl ComponentSnippet {
    /// A component snippet, listed under "Components" as a function, like every
    /// component snippet in TypeScript.
    pub fn component(label: impl Into<String>, body: impl Into<String>) -> Self {
        Self { label: label.into(),
               body: body.into(),
               detail: None,
               section: CompletionSection::Components,
               snippet_type: SnippetType::Function,
               emphasis: None }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = Some(emphasis);
        self
    }

    /// The body as it reads once inserted: each `#{placeholder}` field replaced
    /// by its placeholder text, and `#{}` removed.
    pub fn body_preview(&self) -> String {
        let mut out = String::with_capacity(self.body.len());
        let mut rest = self.body.as_str();
        while let Some(start) = rest.find("#{") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            match after.find('}') {
                Some(end) => {
                    out.push_str(&after[..end]);
                    rest = &after[end + 1..];
                }
                None => {
                    out.push_str(&rest[start..]);
                    rest = "";
                }
            }
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_preview_replaces_fields_with_placeholders() {
        let snippet = ComponentSnippet::component("t", "<Hl>#{content}</Hl>#{}");
        assert_eq!(snippet.body_preview(), "<Hl>content</Hl>");
    }

    #[test]
    fn body_preview_keeps_surrounding_braces() {
        let snippet = ComponentSnippet::component("t", "<Grid none={#{1}} medium={#{2}}>");
        assert_eq!(snippet.body_preview(), "<Grid none={1} medium={2}>");
    }

    #[test]
    fn body_preview_keeps_an_unclosed_field() {
        let snippet = ComponentSnippet::component("t", "a #{b");
        assert_eq!(snippet.body_preview(), "a #{b");
    }
}
