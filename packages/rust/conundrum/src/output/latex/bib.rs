//! The BibTeX file beside the paper. Entries stay as they are in the library, with what BibTeX needs
//! that BibLaTeX writes another way.

use std::collections::HashMap;

use super::symbols::{Printed, printed};

/// Each `@kind{…}` in a BibTeX file, as written.
pub fn split_entries(bibliography: &str) -> Vec<&str> {
    let (mut entries, mut start, mut depth) = (Vec::new(), None, 0usize);
    let mut escaped = false;
    for (i, c) in bibliography.char_indices() {
        match c {
            _ if escaped => {
                escaped = false;
                continue;
            }
            '\\' => escaped = true,
            '@' if depth == 0 => start = Some(i),
            '{' if start.is_some() => depth += 1,
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    entries.extend(start.take().map(|s| &bibliography[s..=i]));
                }
            }
            _ => {}
        }
    }
    entries
}

fn is_definition(entry: &str) -> bool {
    let kind = entry.trim_start_matches('@').trim_start().to_lowercase();
    ["string", "preamble", "comment"].iter().any(|k| kind.starts_with(k))
}

/// The abbreviations a bibliography defines, and its entries by key. The first wins when a key is used
/// twice, which BibTeX wouldn't accept.
pub fn entries(bibliography: &str) -> (Vec<&str>, HashMap<&str, &str>) {
    let mut definitions = Vec::new();
    let mut entries = HashMap::new();
    for entry in split_entries(bibliography) {
        if is_definition(entry) {
            if entry.to_lowercase().trim_start_matches('@').trim_start().starts_with("string") {
                definitions.push(entry);
            }
        } else if let Some((_, key, _)) = parts(entry) {
            entries.entry(key).or_insert(entry);
        }
    }
    (definitions, entries)
}

/// An entry's kind, key and fields.
fn parts(entry: &str) -> Option<(&str, &str, &str)> {
    let (kind, rest) = entry.strip_prefix('@')?.split_once('{')?;
    let (key, fields) = rest.strip_suffix('}')?.split_once(',')?;
    Some((kind.trim(), key.trim(), fields))
}

/// `name = value` for each field, or `None` if they can't be told apart.
fn fields(source: &str) -> Option<Vec<(String, String)>> {
    let mut found = Vec::new();
    let mut rest = source.trim_start();
    while !rest.is_empty() {
        let (name, after) = rest.split_once('=')?;
        let name = name.trim();
        if name.is_empty() || name.contains(|c: char| c.is_whitespace() || "{}\",".contains(c)) {
            return None;
        }
        let (mut depth, mut quoted, mut escaped) = (0i32, false, false);
        let end = after.char_indices().find_map(|(i, c)| {
                                          if escaped {
                                              escaped = false;
                                              return None;
                                          }
                                          match c {
                                              '\\' => escaped = true,
                                              '{' => depth += 1,
                                              '}' => depth -= 1,
                                              '"' if depth == 0 => quoted = !quoted,
                                              ',' if depth == 0 && !quoted => return Some(i),
                                              _ => {}
                                          }
                                          None
                                      });
        if depth != 0 && end.is_none() {
            return None;
        }
        found.push((name.to_lowercase(), after[..end.unwrap_or(after.len())].trim().to_string()));
        rest = end.map(|e| after[e + 1..].trim_start()).unwrap_or("");
    }
    Some(found)
}

fn inner(value: &str) -> &str {
    let value = value.trim();
    value.strip_prefix('{')
         .and_then(|v| v.strip_suffix('}'))
         .or_else(|| value.strip_prefix('"').and_then(|v| v.strip_suffix('"')))
         .unwrap_or(value)
}

/// The kinds of entry only BibLaTeX has, as the nearest BibTeX one.
fn bibtex_kind(kind: &str) -> &str {
    match kind.to_lowercase().as_str() {
        "online" | "electronic" | "www" | "software" | "dataset" | "patent" | "video" | "audio" | "image" => "misc",
        "report" => "techreport",
        "thesis" => "phdthesis",
        "collection" | "mvbook" | "mvcollection" | "reference" | "mvreference" | "bookinbook" => "book",
        "inreference" | "suppbook" | "suppcollection" => "incollection",
        "suppperiodical" => "article",
        "mvproceedings" => "proceedings",
        _ => kind,
    }
}

/// The entry under `key`, ready for BibTeX. One whose fields can't be read stays as it is.
pub fn written(entry: &str, key: &str) -> String {
    let Some((kind, _, source)) = parts(entry) else { return entry.to_string() };
    let Some(mut all) = fields(source) else { return entry.to_string() };
    let value = |all: &[(String, String)], name: &str| all.iter().find(|(n, _)| n == name).map(|(_, v)| inner(v).to_string());
    let mut add = |all: &mut Vec<(String, String)>, name: &str, from: Option<String>| {
        if let Some(from) = from.filter(|f| !f.trim().is_empty()) {
            if value(all, name).is_none() {
                all.push((name.to_string(), format!("{{{from}}}")));
            }
        }
    };
    let year = value(&all, "date").map(|d| d.chars().take_while(char::is_ascii_digit).collect());
    add(&mut all, "year", year);
    for (name, biblatex) in [("journal", "journaltitle"), ("address", "location"), ("school", "institution")] {
        let from = value(&all, biblatex);
        if name != "school" || kind.eq_ignore_ascii_case("thesis") {
            add(&mut all, name, from);
        }
    }
    // The plain styles leave out addresses, which for these is where the source is.
    if ["online", "electronic", "misc", "software", "dataset", "www"].contains(&kind.to_lowercase().as_str()) {
        let url = value(&all, "url").map(|u| format!("\\url{{{u}}}"));
        add(&mut all, "howpublished", url);
    }
    // Private to the library: where a file is on someone's computer, and their own notes.
    let lines: Vec<String> = all.iter()
                                .filter(|(name, _)| !["file", "abstract", "annote", "annotation", "bdsk-file-1", "localfile"].contains(&name.as_str()))
                                .map(|(name, value)| {
                                    let is_address = ["url", "doi", "howpublished", "eprint"].contains(&name.as_str());
                                    format!("  {name} = {}", if is_address { value.clone() } else { readable(value) })
                                })
                                .collect();
    format!("@{}{{{key},\n{}\n}}", bibtex_kind(kind), lines.join(",\n"))
}

/// A field with the characters LaTeX would stop at escaped, unless they are already.
fn readable(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let (mut escaped, mut math) = (false, false);
    for c in value.chars() {
        match c {
            _ if escaped => {
                escaped = false;
                out.push(c);
                continue;
            }
            '\\' => {
                escaped = true;
                out.push(c);
            }
            '$' => {
                math = !math;
                out.push(c);
            }
            '&' | '%' | '#' | '_' if !math => {
                out.push('\\');
                out.push(c);
            }
            c => match printed(c) {
                // In braces, so BibTeX doesn't change the case of the command.
                Printed::Math(command) => out.push_str(&format!("{{\\ensuremath{{{command}}}}}")),
                Printed::Superscript(plain) => out.push_str(&format!("{{\\textsuperscript{{{plain}}}}}")),
                Printed::Subscript(plain) => out.push_str(&format!("{{\\textsubscript{{{plain}}}}}")),
                Printed::Text(command) => out.push_str(command),
                Printed::Nothing | Printed::Emoji => {}
                Printed::Itself | Printed::OtherScript => out.push(c),
            },
        }
    }
    out
}

/// A key as BibTeX and `\cite` can both read it.
pub fn safe_key(key: &str) -> String {
    key.chars()
       .map(|c| if c.is_ascii_alphanumeric() || "-_.:/+".contains(c) { c.to_string() } else { format!("x{:x}", c as u32) })
       .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_found_by_key() {
        let (definitions, found) =
            entries("@string{n = {Norton}}\n@comment{x}\n@book{french, title = {A {B}}}\n@book{french, title = {C}}\n@article{odd, author = {Un");
        assert_eq!(definitions, ["@string{n = {Norton}}"]);
        assert_eq!(found.len(), 1);
        assert_eq!(found["french"], "@book{french, title = {A {B}}}");
    }

    #[test]
    fn biblatex_fields_reach_bibtex() {
        let entry = "@article{a, title = {Cats & dogs 100\\% $a_b$ in β}, date = {2020-05-01}, journaltitle = \"Nature, Physics\", file = {/Users/me/a.pdf}, volume = 3 }";
        assert_eq!(written(entry, "a"),
                   "@article{a,\n  title = {Cats \\& dogs 100\\% $a_b$ in {\\ensuremath{\\beta}}},\n  date = {2020-05-01},\n  journaltitle = \"Nature, Physics\",\n  volume = 3,\n  year = {2020},\n  journal = {Nature, Physics}\n}");
        let site = written("@online{s, title={T}, url={https://a.org/x_y%20z}, year=2021,}", "s");
        assert!(site.starts_with("@misc{s,"), "{site}");
        assert!(site.contains("howpublished = {\\url{https://a.org/x_y%20z}}") && site.contains("year = 2021"), "{site}");
        assert_eq!(written("@book{b, not a field}", "b"), "@book{b, not a field}");
        assert_eq!(safe_key("müller 2020%"), "mxfcllerx202020x25");
    }
}
