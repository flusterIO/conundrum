//! Writes the compiled notes to a SQLite database for `@conundrum/ts/server`, with a full-text
//! search index. Searches match words by prefix (`@conundrum/ts` quotes each word and adds `*`),
//! so there's no stemming, and the prefix indexes keep short prefixes fast.
//!
//! The schema is versioned with `PRAGMA user_version`; bump [`SCHEMA_VERSION`] and the reader in
//! `@conundrum/ts` together.

use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

use conundrum_lang::ecosystem::glue::conundrum_web_types::{
    blog_config::BlogConfig, builder_output::next::BlogFileSummary,
};
use regex::Regex;
use rusqlite::{Connection, params};

use crate::errors::{ConundrumCliError, ConundrumCliResult};

pub const SCHEMA_VERSION: u32 = 1;

const SCHEMA: &str = "
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE notes (
    relative_path TEXT PRIMARY KEY,
    title TEXT,
    summary TEXT,
    subject TEXT,
    topic TEXT,
    user_defined_id TEXT,
    front_matter TEXT,
    tags TEXT NOT NULL,
    html TEXT NOT NULL
);
CREATE INDEX notes_subject ON notes (subject);
CREATE TABLE note_tags (
    relative_path TEXT NOT NULL REFERENCES notes (relative_path),
    tag TEXT NOT NULL,
    PRIMARY KEY (relative_path, tag)
) WITHOUT ROWID;
CREATE INDEX note_tags_tag ON note_tags (tag);
CREATE VIRTUAL TABLE notes_search USING fts5(
    relative_path UNINDEXED,
    title,
    summary,
    subject,
    topic,
    tags,
    body,
    tokenize = 'unicode61 remove_diacritics 2',
    prefix = '2 3'
);
";

fn sql_error(e: rusqlite::Error) -> ConundrumCliError {
    eprintln!("SQLite error: {:#?}", e);
    ConundrumCliError::SerializationError
}

static HIDDEN_BLOCKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<script\b.*?</script>|<style\b.*?</style>|<math\b.*?</math>|<svg\b.*?</svg>").unwrap()
});
static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static ENTITIES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&[a-zA-Z#0-9]+;").unwrap());
static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

/// The visible text of compiled HTML, for the search index: no markup, math markup, scripts or
/// styles. Matches `htmlToPlainText` in `@conundrum/ts`.
pub fn html_to_plain_text(html: &str) -> String {
    let text = HIDDEN_BLOCKS.replace_all(html, " ");
    let text = TAGS.replace_all(&text, " ");
    let text = text.replace("&nbsp;", " ").replace("&amp;", "&");
    let text = ENTITIES.replace_all(&text, " ");
    SPACE.replace_all(&text, " ").trim().to_string()
}

/// Where the database is written before it replaces the one at `path`. It has to end in `.db`:
/// Tailwind skips those, but reads a name it doesn't know as text. The binary data then breaks up
/// the class names in it, and the site's stylesheet with them.
fn building_path(path: &Path) -> PathBuf {
    path.with_extension("building.db")
}

/// Writes `files` and `blog` to a new database at `path`, replacing any database there only once
/// it's complete, so a site reading the old one never sees a half-written file.
pub fn write_sqlite_output(files: &[BlogFileSummary], blog: &BlogConfig, path: &Path) -> ConundrumCliResult<()> {
    let fs_error = |e: std::io::Error| {
        eprintln!("Error: {:#?}", e);
        ConundrumCliError::FsError(path.display().to_string())
    };
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(fs_error)?;
    }
    let temp = building_path(path);
    let _ = std::fs::remove_file(&temp);

    // Sorted, so the same notes always produce the same file (it's committed to git).
    let mut sorted: Vec<&BlogFileSummary> = files.iter().collect();
    sorted.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

    {
        let mut conn = Connection::open(&temp).map_err(sql_error)?;
        // A `.db-journal` file beside the database would be read by Tailwind too. This file is thrown
        // away if anything fails, so it doesn't need one on disk.
        conn.pragma_update_and_check(None, "journal_mode", "MEMORY", |_| Ok(())).map_err(sql_error)?;
        conn.execute_batch(SCHEMA).map_err(sql_error)?;
        conn.pragma_update(None, "user_version", SCHEMA_VERSION).map_err(sql_error)?;
        let tx = conn.transaction().map_err(sql_error)?;
        {
            let mut meta = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)").map_err(sql_error)?;
            let blog_json = serde_json::to_string(blog).map_err(|_| ConundrumCliError::SerializationError)?;
            meta.execute(params!["blog", blog_json]).map_err(sql_error)?;
            meta.execute(params!["generator", format!("cdrm {}", env!("CARGO_PKG_VERSION"))])
                .map_err(sql_error)?;

            let mut note = tx.prepare(
                "INSERT INTO notes (relative_path, title, summary, subject, topic, user_defined_id, front_matter, tags, html)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )
            .map_err(sql_error)?;
            let mut tag = tx.prepare("INSERT OR IGNORE INTO note_tags (relative_path, tag) VALUES (?1, ?2)")
                            .map_err(sql_error)?;
            let mut search = tx.prepare(
                "INSERT INTO notes_search (relative_path, title, summary, subject, topic, tags, body)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )
            .map_err(sql_error)?;

            for file in sorted {
                let fm = file.front_matter.as_ref();
                let title = fm.and_then(|f| f.title.clone());
                let summary = fm.and_then(|f| f.summary.clone());
                let subject = fm.and_then(|f| f.subject.clone());
                let topic = fm.and_then(|f| f.topic.clone());
                let front_matter = match fm {
                    Some(f) => Some(serde_json::to_string(f).map_err(|_| ConundrumCliError::SerializationError)?),
                    None => None,
                };
                let tags = serde_json::to_string(&file.tags).map_err(|_| ConundrumCliError::SerializationError)?;
                note.execute(params![file.relative_path,
                                     title,
                                     summary,
                                     subject,
                                     topic,
                                     fm.and_then(|f| f.user_defined_id.clone()),
                                     front_matter,
                                     tags,
                                     file.html])
                    .map_err(sql_error)?;
                for t in &file.tags {
                    tag.execute(params![file.relative_path, t]).map_err(sql_error)?;
                }
                search.execute(params![file.relative_path,
                                       title,
                                       summary,
                                       subject,
                                       topic,
                                       file.tags.join(" "),
                                       html_to_plain_text(&file.html)])
                      .map_err(sql_error)?;
            }
        }
        tx.commit().map_err(sql_error)?;
        // Merge the search index's segments and drop free pages, for a smaller file.
        conn.execute_batch("INSERT INTO notes_search (notes_search) VALUES ('optimize'); VACUUM;")
            .map_err(sql_error)?;
    }

    std::fs::rename(&temp, path).map_err(fs_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_markup_and_math() {
        let html = r#"<p>Time <span class="katex"><math><mi>t</mi></math>t</span> &amp; space</p><script>x()</script>"#;
        assert_eq!(html_to_plain_text(html), "Time t & space");
    }

    #[test]
    fn the_unfinished_database_ends_in_db() {
        assert_eq!(building_path(Path::new("site/cdrm.db")), Path::new("site/cdrm.building.db"));
    }

    #[test]
    fn writes_a_searchable_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cdrm.db");
        let files = vec![BlogFileSummary { html: "<p>The Lorentz factor as a slope.</p>".to_string(),
                                           tags: vec!["relativity".to_string()],
                                           relative_path: "physics/slope.cdrm".to_string(),
                                           front_matter: None }];
        write_sqlite_output(&files, &BlogConfig::default(), &path).unwrap();
        let conn = Connection::open(&path).unwrap();
        let found: String = conn.query_row(r#"SELECT relative_path FROM notes_search WHERE notes_search MATCH '"lor"*'"#,
                                           [],
                                           |r| r.get(0))
                                .unwrap();
        assert_eq!(found, "physics/slope.cdrm");
        let version: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }
}
