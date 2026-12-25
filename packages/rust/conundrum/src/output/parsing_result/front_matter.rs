use arrow_schema::{Field, Fields};
use gray_matter::Pod;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[cfg(feature = "db")]
use crate::ecosystem::db::db_traits::db_field::DatabaseField;

#[derive(strum_macros::Display, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum FrontMatterKey {
    #[serde(rename = "ignoreParsers")]
    #[strum(to_string = "ignoreParsers")]
    IgnoreParsers,
    #[serde(rename = "title")]
    #[strum(to_string = "title")]
    Title,
    #[serde(rename = "id")]
    #[strum(to_string = "id")]
    Id,
    #[serde(rename = "topic")]
    #[strum(to_string = "topic")]
    Topic,
    #[serde(rename = "subject")]
    #[strum(to_string = "subject")]
    Subject,
    #[serde(rename = "filePath")]
    #[strum(to_string = "filePath")]
    FilePath,
    #[serde(rename = "summary")]
    #[strum(to_string = "summary")]
    Summary,
    #[serde(rename = "persentationMode")]
    #[strum(to_string = "presentationMode")]
    PresentationMode,
    #[serde(rename = "blog_priority")]
    #[strum(to_string = "blog_priority")]
    BlogPriority,
}

/// ## TODO
/// - [ ] Add a meta field that can collect arbitrary front-matter.
#[typeshare]
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, fake::Dummy)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct FrontMatterResult {
    pub ignored_parsers: Vec<String>,
    pub title: Option<String>,
    pub user_defined_id: Option<String>,
    pub file_path: Option<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    pub summary: Option<String>,
    pub presentation_mode: Option<bool>,
    /// Where the blog lists the note: the largest number comes first. Notes without one follow in
    /// their usual order. Left out of the output when unset, so other notes compile to exactly what
    /// they did before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    pub blog_priority: Option<f64>,
}

#[cfg(feature = "db")]
impl DatabaseField for FrontMatterResult {
    /// `blog_priority` is left out on purpose. Only the blog reads it, from `cdrm`'s own output, and
    /// a new column here wouldn't match the tables in databases that already exist.
    fn field_definition(field_key: &'static str, nullable: bool) -> arrow_schema::Field {
        Field::new(
            field_key.to_string(),
            arrow_schema::DataType::Struct(Fields::from(vec![
                <Vec<String>>::field_definition("ignored_parsers", true),
                String::field_definition("title", true),
                String::field_definition("user_defined_id", true),
                String::field_definition("file_path", true),
                String::field_definition("topic", true),
                String::field_definition("subject", true),
                String::field_definition("summary", true),
                bool::field_definition("presentation_mode", true),
            ])),
            nullable,
        )
    }
}

impl FrontMatterResult {
    fn get_optional_string_by_key(data: &mut Pod, k: FrontMatterKey) -> Option<String> {
        let fp = &data.remove(k.to_string());
        match fp.as_string() {
            Ok(s) => match s.is_empty() {
                true => None,
                false => Some(s),
            },
            Err(_) => None,
        }
    }

    fn get_string_vector(data: &mut Pod, k: FrontMatterKey) -> Vec<String> {
        let ignore_parsers = data.remove(k.to_string());
        if ignore_parsers.is_empty() {
            Vec::new()
        } else {
            match ignore_parsers.as_vec() {
                Ok(res) => res.iter().filter_map(|x| x.as_string().ok()).collect(),
                Err(e) => {
                    println!("Front Matter Error ({}): {}", k, e);
                    Vec::new()
                }
            }
        }
    }
    fn get_optional_bool_by_key(data: &mut Pod, k: FrontMatterKey) -> Option<bool> {
        let fp = &data.remove(k.to_string());
        match fp.as_bool().is_ok_and(|x| x) {
            true => Some(true),
            false => None,
        }
    }

    /// A whole or decimal number. Anything else counts as unset.
    fn get_optional_number_by_key(data: &mut Pod, yaml: &str, k: FrontMatterKey) -> Option<f64> {
        let key = k.to_string();
        // `.nan` and `.inf` are numbers in YAML, and `gray_matter` turns them into 0.
        let written = yaml.lines().find_map(|line| line.strip_prefix(key.as_str())?.trim_start().strip_prefix(':'));
        if written.is_some_and(|value| {
                      let value = value.trim().trim_start_matches(['+', '-']).to_lowercase();
                      value.starts_with(".nan") || value.starts_with(".inf")
                  })
        {
            return None;
        }
        match data.remove(key) {
            Pod::Integer(n) => Some(n as f64),
            Pod::Float(n) if n.is_finite() => Some(n),
            _ => None,
        }
    }
}

pub trait FrontMatterParser {
    /// `yaml` is the text `data` was read from.
    fn from_gray_matter(data: Pod, yaml: &str) -> FrontMatterResult;
}

impl FrontMatterParser for FrontMatterResult {
    fn from_gray_matter(data: Pod, yaml: &str) -> FrontMatterResult {
        let mut p = data.clone();

        FrontMatterResult {
            ignored_parsers: FrontMatterResult::get_string_vector(
                &mut p,
                FrontMatterKey::IgnoreParsers,
            ),
            subject: FrontMatterResult::get_optional_string_by_key(&mut p, FrontMatterKey::Subject),
            topic: FrontMatterResult::get_optional_string_by_key(&mut p, FrontMatterKey::Topic),
            file_path: FrontMatterResult::get_optional_string_by_key(
                &mut p,
                FrontMatterKey::FilePath,
            ),
            title: FrontMatterResult::get_optional_string_by_key(&mut p, FrontMatterKey::Title),
            user_defined_id: FrontMatterResult::get_optional_string_by_key(
                &mut p,
                FrontMatterKey::Id,
            ),
            summary: FrontMatterResult::get_optional_string_by_key(&mut p, FrontMatterKey::Summary),
            presentation_mode: FrontMatterResult::get_optional_bool_by_key(
                &mut p,
                FrontMatterKey::PresentationMode,
            ),
            blog_priority: FrontMatterResult::get_optional_number_by_key(
                &mut p,
                yaml,
                FrontMatterKey::BlogPriority,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::parsing_result::mdx_parsing_result::MdxParsingResult;

    fn front_matter(yaml: &str) -> FrontMatterResult {
        MdxParsingResult::from_initial_mdx_content(&format!("---\ntitle: A note\n{}---\n\nText\n", yaml))
            .front_matter
            .expect("The note has front matter")
    }

    #[test]
    fn reads_blog_priority_as_a_number() {
        assert_eq!(front_matter("blog_priority: 10\n").blog_priority, Some(10.0));
        assert_eq!(front_matter("blog_priority: 2.5\n").blog_priority, Some(2.5));
        assert_eq!(front_matter("blog_priority: -1\n").blog_priority, Some(-1.0));
        assert_eq!(front_matter("blog_priority: 0.0\n").blog_priority, Some(0.0));
    }

    #[test]
    fn a_blog_priority_that_isnt_a_number_is_unset() {
        for yaml in ["blog_priority: high\n", "blog_priority:\n", "blog_priority: .nan\n", "blog_priority: -.inf\n", "blog_priority: [1]\n"] {
            let fm = front_matter(yaml);
            assert_eq!(fm.blog_priority, None, "{}", yaml);
            assert_eq!(fm.title.as_deref(), Some("A note"), "{}", yaml);
        }
    }

    #[test]
    fn notes_without_a_blog_priority_are_written_as_before() {
        let json = serde_json::to_string(&front_matter("")).unwrap();
        assert!(!json.contains("blog_priority"), "{}", json);
        let old: FrontMatterResult = serde_json::from_str(&json).unwrap();
        assert_eq!(old.blog_priority, None);
        let json = serde_json::to_string(&front_matter("blog_priority: 3\n")).unwrap();
        assert!(json.contains("\"blog_priority\":3.0"), "{}", json);
    }
}
