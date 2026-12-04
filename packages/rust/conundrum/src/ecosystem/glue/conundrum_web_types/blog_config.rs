use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How a project's notes are presented as a blog: the `blog` section of `cdrm_config`, copied
/// into the builder output for the web components (`@conundrum/ts/ui/blog`).
///
/// Every field is optional; an empty section lists every note that has a `title` and `summary`.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct BlogConfig {
    /// How `cdrm` stores the compiled notes for the website. Default: `sqlite`.
    pub storage: BlogStorage,
    /// The blog's heading. Default: the project's `name`.
    pub title: Option<String>,
    /// A sentence or two under the heading. Default: the project's `desc`.
    pub description: Option<String>,
    /// Posts to feature at the top of the blog, by relative path (e.g.
    /// `blog_posts/launch.cdrm`). The first is the lead.
    pub featured: Vec<String>,
    /// Tags listed first in the sidebar, in this order.
    pub featured_tags: Vec<String>,
    /// Subjects listed first, in this order. Others follow in the order they first appear.
    pub subject_order: Vec<String>,
    /// Colors for subjects, as any CSS color (e.g. `"#0ba5e9"`). Subjects without one get a
    /// color derived from their name. A list rather than a map, because config files can change
    /// the case of map keys.
    pub subject_colors: Vec<BlogSubjectColor>,
    /// Subjects left out of the blog's listings. Their posts are still published.
    pub hidden_subjects: Vec<String>,
    /// How many posts each subject shows on the blog's front page, with a link to the rest.
    /// Default: 5.
    pub posts_per_subject: Option<u32>,
    /// Relative path prefixes left out of the blog's listings (e.g. `legal/`). Their notes are
    /// still published.
    pub hidden_paths: Vec<String>,
}

/// A subject's color, for `BlogConfig::subject_colors`.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
pub struct BlogSubjectColor {
    pub subject: String,
    /// Any CSS color.
    pub color: String,
}

/// The file `cdrm` writes the compiled notes to, for `BlogConfig::storage`.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BlogStorage {
    /// One JSON file with every note. Simple, but the whole file is loaded at once.
    Json,
    /// A SQLite database with a full-text search index (`@conundrum/ts/server` reads it).
    #[default]
    Sqlite,
}

impl BlogStorage {
    /// The output file's extension, without the dot.
    pub fn extension(&self) -> &'static str {
        match self {
            BlogStorage::Json => "json",
            BlogStorage::Sqlite => "db",
        }
    }
}
