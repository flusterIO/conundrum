//! Finds a script's `import` statements without running it, so its modules can be loaded first,
//! and so a host can tell which modules a note uses.

/// One `import` in a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImportStatement {
    /// The module's name, or `None` when it isn't written as plain text.
    pub path: Option<String>,
    pub alias: Option<String>,
    /// Outside every function and block, so it counts for the blocks below too.
    pub top_level: bool,
    /// The bytes of the name in the script, between its quotes.
    pub path_range: std::ops::Range<usize>,
}

/// Every `import` in `source`, in order, apart from ones in comments and strings.
pub(crate) fn imports_in(source: &str) -> Vec<ImportStatement> {
    if !source.contains("import") {
        return Vec::new();
    }
    let mut scanner = Scanner { source,
                                at: 0,
                                found: Vec::new() };
    scanner.code(false, 0);
    scanner.found
}

struct Scanner<'a> {
    source: &'a str,
    at: usize,
    found: Vec<ImportStatement>,
}

impl Scanner<'_> {
    fn rest(&self) -> &str {
        &self.source[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }

    /// Reads code to the end, or, inside `${…}`, to the brace that closes it.
    fn code(&mut self, interpolation: bool, outer_depth: usize) {
        let mut depth = outer_depth;
        let mut after_dot = false;
        while let Some(c) = self.peek() {
            if self.skip_comment() {
                continue;
            }
            match c {
                '"' | '`' | '\'' => {
                    self.text(depth);
                }
                '#' if self.raw_string_hashes().is_some() => {
                    self.text(depth);
                }
                '{' | '(' | '[' => {
                    depth += 1;
                    self.next();
                }
                '}' | ')' | ']' => {
                    self.next();
                    if interpolation && c == '}' && depth == outer_depth {
                        return;
                    }
                    depth = depth.saturating_sub(1);
                }
                c if c.is_alphanumeric() || c == '_' => {
                    let word = self.word();
                    if word == "import" && !after_dot {
                        self.import(depth);
                    }
                }
                _ => {
                    self.next();
                }
            }
            if !c.is_whitespace() {
                after_dot = c == '.';
            }
        }
    }

    fn word(&mut self) -> String {
        let end = self.rest().find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(self.rest().len());
        let word = self.rest()[..end].to_string();
        self.at += end;
        word
    }

    fn import(&mut self, depth: usize) {
        self.skip_blank();
        let (mut path, mut path_range) = (None, self.at..self.at);
        if matches!(self.peek(), Some('"' | '`' | '#')) {
            if let Some((text, range)) = self.text(depth) {
                (path, path_range) = (Some(text), range);
            }
        }
        self.skip_blank();
        let before = self.at;
        let mut alias = None;
        if self.peek().is_some_and(char::is_alphabetic) && self.word() == "as" {
            self.skip_blank();
            alias = Some(self.word()).filter(|a| !a.is_empty());
        } else {
            self.at = before;
            // Anything else after the name means it was calculated: `"fluster/" + name`.
            if !matches!(self.peek(), None | Some(';' | '}')) {
                path = None;
            }
        }
        self.found.push(ImportStatement { path,
                                          alias,
                                          top_level: depth == 0,
                                          path_range });
    }

    fn skip_blank(&mut self) {
        loop {
            if self.peek().is_some_and(char::is_whitespace) {
                self.next();
            } else if !self.skip_comment() {
                return;
            }
        }
    }

    /// Skips a comment, if one starts here. Rhai's block comments nest.
    fn skip_comment(&mut self) -> bool {
        if self.rest().starts_with("//") {
            self.at += self.rest().find('\n').unwrap_or(self.rest().len());
            return true;
        }
        if !self.rest().starts_with("/*") {
            return false;
        }
        let mut depth = 0;
        while self.at < self.source.len() {
            if self.rest().starts_with("/*") {
                depth += 1;
                self.at += 2;
            } else if self.rest().starts_with("*/") {
                depth -= 1;
                self.at += 2;
                if depth == 0 {
                    break;
                }
            } else {
                self.next();
            }
        }
        true
    }

    /// The number of `#` before the quote of a raw string (`#"…"#`) starting here.
    fn raw_string_hashes(&self) -> Option<usize> {
        let hashes = self.rest().chars().take_while(|c| *c == '#').count();
        (hashes > 0 && self.rest()[hashes..].starts_with('"')).then_some(hashes)
    }

    /// Skips a string or character. Returns its text and where that is, when it has no escapes or
    /// interpolation and so reads exactly as written.
    fn text(&mut self, depth: usize) -> Option<(String, std::ops::Range<usize>)> {
        if let Some(hashes) = self.raw_string_hashes() {
            let start = self.at + hashes + 1;
            let close = format!("\"{}", "#".repeat(hashes));
            let length = self.source[start..].find(&close).unwrap_or(self.source.len() - start);
            self.at = (start + length + close.len()).min(self.source.len());
            return Some((self.source[start..start + length].to_string(), start..start + length));
        }
        let quote = self.next()?;
        let start = self.at;
        let mut plain = true;
        while let Some(c) = self.peek() {
            if c == '\\' && quote != '`' {
                plain = false;
                self.next();
                self.next();
            } else if quote == '`' && self.rest().starts_with("${") {
                plain = false;
                self.at += 2;
                // One deeper: an import in there isn't at the top level.
                self.code(true, depth + 1);
            } else {
                self.next();
                if c == quote {
                    // Two backticks in a row are one, in the text.
                    if quote == '`' && self.peek() == Some('`') {
                        plain = false;
                        self.next();
                        continue;
                    }
                    let range = start..self.at - 1;
                    return plain.then(|| (self.source[range.clone()].to_string(), range));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(source: &str) -> Vec<(Option<String>, Option<String>, bool)> {
        imports_in(source).into_iter().map(|i| (i.path, i.alias, i.top_level)).collect()
    }

    fn import(path: &str, alias: &str, top_level: bool) -> (Option<String>, Option<String>, bool) {
        (Some(path.to_string()), Some(alias.to_string()), top_level)
    }

    #[test]
    fn finds_imports_however_they_are_written() {
        for source in ["import \"fluster/lab\" as lab;",
                       "import\n  \"fluster/lab\"\n  as\n  lab\n;",
                       "import /* x */ \"fluster/lab\" /* y */ as lab // z",
                       "import `fluster/lab` as lab;",
                       "import #\"fluster/lab\"# as lab;",
                       "let x = 1;import \"fluster/lab\" as lab;let y = 2;"]
        {
            assert_eq!(found(source), [import("fluster/lab", "lab", true)], "{source}");
        }
        assert_eq!(found("import \"a\" as a; import \"b\" as b;"), [import("a", "a", true), import("b", "b", true)]);
        assert_eq!(found("import \"a\";"), [(Some("a".into()), None, true)]);
    }

    #[test]
    fn ignores_text_that_only_looks_like_an_import() {
        for source in ["// import \"a\" as a;",
                       "/* import \"a\" as a; /* nested */ import \"a\" as a; */",
                       "let s = \"import \\\"a\\\" as a;\";",
                       "let s = `import \"a\" as a;`;",
                       "let s = #\"import \"a\" as a;\"#;",
                       "let important = 1; reimport(); my_import;",
                       "x.import",
                       "let c = '\"'; let d = '\\''; // import \"a\" as a;"]
        {
            assert!(found(source).is_empty(), "{source}: {:?}", found(source));
        }
        assert_eq!(found("let c = '\"'; import \"a\" as a;"), [import("a", "a", true)]);
        assert_eq!(found("let s = `it's`; import \"a\" as a;"), [import("a", "a", true)]);
    }

    #[test]
    fn knows_which_imports_are_at_the_top_level() {
        assert_eq!(found("fn f() { import \"a\" as a; a::x() } import \"b\" as b;"),
                   [import("a", "a", false), import("b", "b", true)]);
        assert_eq!(found("if true { import \"a\" as a; }"), [import("a", "a", false)]);
        assert_eq!(found("let m = #{ x: 1 }; import \"b\" as b;"), [import("b", "b", true)]);
        assert_eq!(found("let s = `${ { import \"a\" as a; a::x() } } and ${1}`; import \"b\" as b;"),
                   [import("a", "a", false), import("b", "b", true)]);
    }

    #[test]
    fn a_calculated_name_has_no_path() {
        for source in ["import name as lab;", "import \"fluster/\" + name as lab;", "import `fluster/${name}` as lab;",
                       "import (\"a\") as lab;", "import \"a\\u0062\" as lab;"]
        {
            let imports = imports_in(source);
            assert_eq!(imports.len(), 1, "{source}");
            assert_eq!(imports[0].path, None, "{source}");
        }
    }

    #[test]
    fn unfinished_code_ends_quietly() {
        for source in ["import", "import \"a", "import \"a\" as", "import `${", "/* import", "import #\"a", "import \"a\\", "}}} import \"é\" as é"] {
            imports_in(source);
        }
    }

    #[test]
    fn the_range_is_the_name_in_the_source() {
        let source = "let é = 1; import \"fluster/lab\" as lab;";
        assert_eq!(&source[imports_in(source)[0].path_range.clone()], "fluster/lab");
    }
}
