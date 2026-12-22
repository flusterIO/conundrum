//! SQL on tables in memory, and only those.
//!
//! Polars' SQL can read files (`SELECT * FROM read_csv('/some/path')`), and a note can come from
//! anyone. So a query runs only if it's a single `SELECT`, every table in it is one it was given,
//! and the plan Polars makes from it reads nothing else. Each check would do by itself.

use polars::{prelude::*, sql::{SQLContext, extract_table_identifiers}};

/// The most rows a query may give.
const MAX_ROWS: usize = 1_000_000;

/// Words that give a different answer each time, which saved results can't have.
const CHANGING: [&str; 6] = ["now", "random", "rand", "current_timestamp", "current_date", "current_time"];

/// Runs `query`. `table` gives a table by the name the query uses, or why there's none.
pub(super) fn run_sql(query: &str, mut table: impl FnMut(&str) -> Result<DataFrame, String>) -> Result<DataFrame, String> {
    let words = words(query)?;
    let first = words.first().map(|w| w.text.to_lowercase()).unwrap_or_default();
    if first != "select" && first != "with" {
        return Err("SQL here can only read: start with `SELECT` or `WITH`.".to_string());
    }
    for word in &words {
        let text = word.text.to_lowercase();
        if word.called && (text.starts_with("read_") || text.starts_with("scan_")) {
            return Err(format!("`{}` isn't allowed. SQL can only use your datasets and tables.", word.text));
        }
        if CHANGING.contains(&text.as_str()) && !word.quoted {
            return Err(format!("`{}` isn't allowed, because it gives a different answer each time.", word.text));
        }
    }

    let mut context = SQLContext::new();
    let names = extract_table_identifiers(query, true, true).map_err(|e| e.to_string())?;
    // Names made by the query itself (`WITH a AS …`) are listed too, and aren't ours to find.
    let mut missing = None;
    for name in names {
        match table(&name) {
            Ok(frame) => context.register(&name, frame.lazy()),
            Err(problem) => {
                missing.get_or_insert(problem);
            }
        }
    }
    let frame = context.execute(query).map_err(|e| missing.unwrap_or_else(|| e.to_string()))?;
    if reads_elsewhere(&frame.logical_plan) {
        return Err("SQL can only use your datasets and tables.".to_string());
    }
    let result = frame.limit(MAX_ROWS as IdxSize + 1).collect().map_err(|e| e.to_string())?;
    if result.height() > MAX_ROWS {
        return Err("The query gives more than 1,000,000 rows. Add a `LIMIT`.".to_string());
    }
    Ok(result)
}

fn reads_elsewhere(plan: &DslPlan) -> bool {
    plan.into_iter().any(|step| matches!(step, DslPlan::Scan { .. }))
}

struct Word {
    text: String,
    quoted: bool,
    /// A `(` follows, so it's a function.
    called: bool,
}

/// The query's words, without text values and comments.
fn words(query: &str) -> Result<Vec<Word>, String> {
    let chars: Vec<char> = query.chars().collect();
    let mut words: Vec<Word> = Vec::new();
    let mut at = 0;
    // Whether only blanks and comments came since the last word.
    let mut just_after = false;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        if c.is_whitespace() {
            at += 1;
        } else if c == '-' && next == Some('-') {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            loop {
                match (chars.get(at), chars.get(at + 1)) {
                    (Some('/'), Some('*')) => (depth, at) = (depth + 1, at + 2),
                    (Some('*'), Some('/')) => (depth, at) = (depth - 1, at + 2),
                    (Some(_), _) => at += 1,
                    (None, _) => return Err("A comment in the SQL isn't closed.".to_string()),
                }
                if depth == 0 {
                    break;
                }
            }
        } else if matches!(c, '\'' | '"' | '`') {
            let mut text = String::new();
            at += 1;
            loop {
                match chars.get(at) {
                    None => return Err(format!("A {} in the SQL isn't closed.", c)),
                    Some(q) if *q == c && chars.get(at + 1) == Some(&c) => {
                        text.push(c);
                        at += 2;
                    }
                    Some(q) if *q == c => {
                        at += 1;
                        break;
                    }
                    Some(other) => {
                        text.push(*other);
                        at += 1;
                    }
                }
            }
            just_after = c != '\'';
            if just_after {
                words.push(Word { text,
                                  quoted: true,
                                  called: false });
            }
        } else if c.is_alphanumeric() || c == '_' {
            let start = at;
            while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '_') {
                at += 1;
            }
            words.push(Word { text: chars[start..at].iter().collect(),
                              quoted: false,
                              called: false });
            just_after = true;
        } else {
            if c == '(' && just_after {
                if let Some(last) = words.last_mut() {
                    last.called = true;
                }
            }
            just_after = false;
            at += 1;
        }
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs() -> DataFrame {
        df!("t" => [1i64, 2, 3], "v" => [10.0, 20.0, 30.0], "now" => ["a", "b", "c"]).unwrap()
    }

    fn sql(query: &str) -> Result<DataFrame, String> {
        run_sql(query, |name| match name {
            "self" | "run-4" => Ok(runs()),
            _ => Err(format!("There's no dataset `{name}`.")),
        })
    }

    #[test]
    fn reads_the_tables_it_is_given() {
        assert_eq!(sql("SELECT t FROM self WHERE v > 15").unwrap().height(), 2);
        assert_eq!(sql("select * from \"run-4\" order by v desc limit 1").unwrap().height(), 1);
        assert_eq!(sql("WITH big AS (SELECT * FROM self WHERE t > 1) SELECT COUNT(*) AS n FROM big").unwrap().height(), 1);
        assert_eq!(sql("SELECT a.t FROM self a JOIN \"run-4\" b ON a.t = b.t").unwrap().height(), 3);
        assert_eq!(sql("-- a comment\nSELECT \"now\" FROM self").unwrap().height(), 3);
        assert_eq!(sql("SELECT 'read_csv(' AS note, t FROM self").unwrap().height(), 3);
    }

    #[test]
    fn says_what_is_wrong() {
        assert!(sql("SELECT * FROM nothing").unwrap_err().contains("There's no dataset `nothing`"));
        assert!(sql("SELECT missing FROM self").unwrap_err().contains("missing"));
        assert!(sql("").is_err());
        assert!(sql("SELECT 'open FROM self").unwrap_err().contains("isn't closed"));
        assert!(sql("SELECT random() FROM self").unwrap_err().contains("different answer"));
    }

    #[test]
    fn never_reads_a_file() {
        let file = std::env::temp_dir().join(format!("table-sql-{}.csv", std::process::id()));
        std::fs::write(&file, "secret,t\nhidden-value,1\n").unwrap();
        let path = file.to_str().unwrap();
        let sources = [format!("read_csv('{path}')"), format!("READ_CSV('{path}')"), format!("read_csv ('{path}')"),
                       format!("read_csv/* x */('{path}')"), format!("read_csv -- x\n('{path}')"),
                       format!("\"read_csv\"('{path}')"), format!("read_parquet('{path}')"), format!("read_ipc('{path}')"),
                       format!("read_json('{path}')"), format!("'{path}'"), format!("\"{path}\""), format!("`{path}`"),
                       format!("scan_csv('{path}')")];
        for source in &sources {
            for query in [format!("SELECT * FROM {source}"),
                          format!("WITH a AS (SELECT * FROM {source}) SELECT * FROM a"),
                          format!("SELECT * FROM self JOIN {source} AS b USING (t)"),
                          format!("SELECT t FROM self UNION ALL SELECT t FROM {source}"),
                          format!("SELECT * FROM (SELECT * FROM {source}) AS b"),
                          format!("SELECT * FROM self WHERE t IN (SELECT t FROM {source})"),
                          format!("CREATE TABLE x AS SELECT * FROM {source}")]
            {
                match sql(&query) {
                    Ok(frame) => panic!("ran: {query}\n{frame}"),
                    Err(problem) => assert!(!problem.contains("hidden-value"), "{query}: {problem}"),
                }
            }
        }
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn only_reads() {
        for query in ["DROP TABLE self", "DELETE FROM self", "TRUNCATE TABLE self", "SHOW TABLES", "EXPLAIN SELECT * FROM self",
                      "SELECT 1; DROP TABLE self", "CREATE TABLE x AS SELECT * FROM self"]
        {
            assert!(sql(query).is_err(), "{query}");
        }
    }
}
