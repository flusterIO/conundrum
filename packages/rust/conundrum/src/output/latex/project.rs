//! Puts the paper together: what the target's markers stand for, and a preamble with only the packages
//! this note needs.

use std::collections::{BTreeSet, HashMap};

use super::{
    bib,
    escape::{code, reaches_outside, text},
    marker, math,
    symbols::{Printed, is_cjk, printed},
};

pub struct Settings {
    pub a4: bool,
    /// In points.
    pub font_size: f64,
    /// The author and date below the title.
    pub title_block: bool,
    /// A table of contents, for notes without one of their own.
    pub contents: bool,
    pub author: String,
    pub date: String,
}

pub struct Paper {
    /// `main.tex`.
    pub main: String,
    /// `references.bib`, when something is cited.
    pub bibliography: Option<String>,
    /// In words for the person exporting it.
    pub warnings: Vec<String>,
}

/// The paper from a note compiled for the LaTeX target. `picture` gives the file for a picture's kind,
/// reference and name, if there is one.
pub fn write(source: &str,
             bibliography: &str,
             settings: &Settings,
             picture: &mut dyn FnMut(&str, &str, &str) -> Option<String>)
             -> Paper {
    let (definitions, entries) = bib::entries(bibliography);
    let mut writer = Writer { notes: marker::all(source, marker::NOTE_TEXT).into_iter()
                                                                           .filter_map(|a| Some((a.first()?.clone(), a.get(1)?.clone())))
                                                                           .collect(),
                              seen_notes: BTreeSet::new(),
                              waiting_notes: Vec::new(),
                              in_title: true,
                              entries: &entries,
                              cited: Vec::new(),
                              missing: BTreeSet::new(),
                              code_characters: BTreeSet::new(),
                              picture };
    let title = marker::all(source, marker::TITLE).into_iter().next().and_then(|a| a.into_iter().next());
    let title = title.map(|t| writer.settle(&t));
    writer.in_title = false;
    let body = joined_equations(writer.settle(source).trim());

    let mut warnings: Vec<String> =
        writer.missing.iter().map(|key| format!("No source could be read for the citation “{key}”")).collect();
    let mut main = String::new();
    if let Some(title) = &title {
        let (author, date) = if settings.title_block { (writer.settle(&text(&settings.author)), writer.settle(&text(&settings.date))) } else { Default::default() };
        main += &format!("\\title{{{title}}}\n\\author{{{author}}}\n\\date{{{date}}}\n\n\\begin{{document}}\n\n\\maketitle\n\n");
    } else {
        main += "\\begin{document}\n\n";
    }
    if settings.contents && !uses(&body, "\\tableofcontents") {
        main += "\\tableofcontents\n\n";
    }
    main += &body;
    let cited: Vec<String> = writer.cited.iter().map(|key| bib::written(entries[key.as_str()], &bib::safe_key(key))).collect();
    if !cited.is_empty() {
        main += "\n\n\\bibliographystyle{unsrt}\n\\bibliography{references}";
    }
    main += "\n\n\\end{document}\n";
    let bibliography = (!cited.is_empty()).then(|| {
                                              let definitions: Vec<String> = definitions.into_iter()
                                                                                        .filter(|d| reaches_outside(d).is_none())
                                                                                        .map(String::from)
                                                                                        .collect();
                                              [definitions, cited].concat().join("\n\n") + "\n"
                                          });
    let everything = format!("{main}{}", bibliography.as_deref().unwrap_or_default());
    let other_scripts = everything.chars().any(|c| printed(c) == Printed::OtherScript);
    if other_scripts {
        warnings.push(String::from("Some characters need XeLaTeX: choose it as the compiler in Overleaf, or run latexmk -xelatex"));
    }
    let preamble = preamble(&everything, settings, other_scripts, &writer.code_characters);
    Paper { main: format!("{preamble}\n{main}"),
            bibliography,
            warnings }
}

struct Writer<'a> {
    notes: HashMap<String, String>,
    seen_notes: BTreeSet<String>,
    /// Footnotes whose number is printed and whose text isn't yet.
    waiting_notes: Vec<String>,
    /// Where LaTeX has a footnote of its own, `\thanks`.
    in_title: bool,
    entries: &'a HashMap<&'a str, &'a str>,
    /// In the order they're first cited.
    cited: Vec<String>,
    missing: BTreeSet<String>,
    /// Characters in code that `listings` has to be told about.
    code_characters: BTreeSet<char>,
    picture: &'a mut dyn FnMut(&str, &str, &str) -> Option<String>,
}

impl Writer<'_> {
    fn settle(&mut self, source: &str) -> String {
        // Where the last citation ended, for one right after it to join.
        let mut last_citation = None;
        marker::replace(source, |name, arguments, out| {
            let argument = |i: usize| arguments.get(i).map(String::as_str).unwrap_or_default();
            match name {
                marker::PICTURE => {
                    let written = self.picture(argument(0), argument(1), argument(2), argument(3));
                    out.push_str(&written);
                }
                marker::CODE => {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push('\n');
                    }
                    let written = self.listing(argument(0), argument(1), argument(2));
                    out.push_str(&written);
                }
                marker::CODE_BOX => {
                    let written = self.settle(&code_box(argument(0)));
                    out.push_str(&written);
                }
                marker::CITE => {
                    let key = argument(0);
                    let can_use = self.entries.get(key).is_some_and(|entry| reaches_outside(entry).is_none());
                    if !can_use {
                        self.missing.insert(key.to_string());
                        out.push_str(&format!("\\textbf{{{{[}}{}?{{]}}}}", text(key)));
                        return;
                    }
                    if !self.cited.iter().any(|k| k == key) {
                        self.cited.push(key.to_string());
                    }
                    let key = bib::safe_key(key);
                    if last_citation == Some(out.len()) {
                        out.pop();
                        out.push_str(&format!(",{key}}}"));
                    } else {
                        // On the same line as the word before it.
                        out.push_str(&format!("\\cite{{{key}}}"));
                    }
                    last_citation = Some(out.len());
                }
                marker::NOTE => {
                    let written = self.note(argument(0), false);
                    out.push_str(&written);
                }
                marker::NOTE_MARK => {
                    let written = self.note(argument(0), true);
                    out.push_str(&written);
                }
                marker::NOTES => out.push_str(&self.waiting_notes()),
                _ => {}
            }
        })
    }

    fn note(&mut self, key: &str, only_mark: bool) -> String {
        let anchor = super::escape::label("fn", key);
        if self.seen_notes.contains(key) {
            return format!("\\textsuperscript{{\\ref{{{anchor}}}}}");
        }
        let Some(body) = self.notes.get(key).cloned() else { return String::from("\\textsuperscript{?}") };
        // A footnote can't have one of its own.
        let body = marker::replace(&body, |name, arguments, out| {
            if ![marker::NOTE, marker::NOTE_MARK, marker::NOTES].contains(&name) {
                out.push_str(&marker::write(name, &arguments.iter().map(String::as_str).collect::<Vec<_>>()));
            }
        });
        let body = self.settle(&body);
        if self.in_title {
            return format!("\\thanks{{{}}}", body.trim());
        }
        self.seen_notes.insert(key.to_string());
        let body = format!("\\label{{{anchor}}}{}", body.trim());
        if only_mark {
            self.waiting_notes.push(body);
            String::from("\\footnotemark{}")
        } else {
            format!("\\footnote{{{body}}}")
        }
    }

    fn waiting_notes(&mut self) -> String {
        let waiting = std::mem::take(&mut self.waiting_notes);
        let mut out = String::new();
        for (i, body) in waiting.iter().enumerate() {
            // The marks have counted past all but the last.
            if i == 0 && waiting.len() > 1 {
                out += &format!("\\addtocounter{{footnote}}{{-{}}}", waiting.len() - 1);
            } else if i > 0 {
                out += "\\stepcounter{footnote}";
            }
            out += &format!("\\footnotetext{{{body}}}");
        }
        out
    }

    fn picture(&mut self, kind: &str, reference: &str, name: &str, placement: &str) -> String {
        let Some(path) = (self.picture)(kind, reference, name) else {
            return match placement {
                marker::EMOJI => name.chars().filter(|c| !matches!(printed(*c), Printed::Emoji)).map(|c| text(&c.to_string())).collect(),
                _ => self.settle(&format!("\\placeholder{{{}}}", text(name))),
            };
        };
        match placement {
            marker::EMOJI => format!("\\raisebox{{-0.15em}}{{\\includegraphics[height=1em]{{{path}}}}}"),
            marker::QR_CODE => format!("\\includegraphics[width=3cm]{{{path}}}"),
            marker::INLINE => format!("\\includegraphics[max width=\\linewidth]{{{path}}}"),
            marker::SMALL_FIGURE => format!("\\includegraphics[max width=\\linewidth,max height=0.25\\textheight]{{{path}}}"),
            _ => format!("\\includegraphics[max width=\\linewidth,max height=0.5\\textheight]{{{path}}}"),
        }
    }

    fn listing(&mut self, content: &str, language: &str, title: &str) -> String {
        let content: String = content.chars().filter(|c| printed(*c) != Printed::Nothing).collect();
        if content.contains("\\end{lstlisting}") || content.chars().any(|c| !c.is_ascii() && listings_character(c).is_none()) {
            let title = if title.trim().is_empty() { String::new() } else { format!("{}\\\\\n", text(title)) };
            let lines = code_lines(&content).join("\\\\\n");
            return self.settle(&format!("\\begin{{flushleft}}\n\\small\n{title}{lines}\n\\end{{flushleft}}"));
        }
        self.code_characters.extend(content.chars().filter(|c| !c.is_ascii()));
        let mut options: Vec<String> = Vec::new();
        options.extend(listings_language(language).map(|l| format!("language={l}")));
        if !title.trim().is_empty() {
            options.push(format!("title={{{}}}", self.settle(&text(title))));
        }
        let options = if options.is_empty() { String::new() } else { format!("[{}]", options.join(", ")) };
        format!("\\begin{{lstlisting}}{options}\n{content}\n\\end{{lstlisting}}")
    }
}

/// Code where `lstlisting` can't be: one line after another, with its spaces.
fn code_box(content: &str) -> String {
    format!("\\begin{{tabular}}{{@{{}}l@{{}}}}{}\\end{{tabular}}", code_lines(content).join("\\\\"))
}

fn code_lines(content: &str) -> Vec<String> {
    content.trim_matches('\n')
           .lines()
           .map(|line| if line.trim().is_empty() { String::from("~") } else { format!("\\texttt{{{}}}", code(line).replace(' ', "~")) })
           .collect()
}

/// How `listings` can print a character besides ASCII. It reads bytes, so it would trip over the
/// character itself.
fn listings_character(c: char) -> Option<String> {
    match printed(c) {
        Printed::Math(_) | Printed::Text(_) | Printed::Superscript(_) | Printed::Subscript(_) if c != '—' => return Some(code(&c.to_string())),
        _ => {}
    }
    Some(String::from(match c {
        'ß' => "\\ss{}",
        'ÿ' => "\\\"y",
        // The same places in the fonts of every engine.
        'À'..='þ' => return Some(format!("\\char{} ", c as u32)),
        '¡' => "\\textexclamdown{}",
        '¿' => "\\textquestiondown{}",
        '£' => "\\pounds{}",
        '§' => "\\S{}",
        '©' => "\\textcopyright{}",
        '«' => "\\guillemotleft{}",
        '»' => "\\guillemotright{}",
        '–' => "\\textendash{}",
        '—' => "\\textemdash{}",
        '‘' => "\\textquoteleft{}",
        '’' => "\\textquoteright{}",
        '“' => "\\textquotedblleft{}",
        '”' => "\\textquotedblright{}",
        '•' => "\\textbullet{}",
        '…' => "\\ldots{}",
        '€' => "\\texteuro{}",
        _ => return None,
    }))
}

/// The languages `listings` knows, by the names used in notes.
fn listings_language(language: &str) -> Option<&'static str> {
    Some(match language {
        "python" | "py" => "Python",
        "c" => "C",
        "cpp" | "c++" => "C++",
        "java" => "Java",
        "r" => "R",
        "matlab" => "Matlab",
        "octave" => "Octave",
        "haskell" | "hs" => "Haskell",
        "sql" => "SQL",
        "bash" | "sh" | "shell" | "zsh" => "bash",
        "html" => "HTML",
        "xml" => "XML",
        "fortran" => "Fortran",
        "ruby" | "rb" => "Ruby",
        "perl" => "Perl",
        "php" => "PHP",
        "pascal" => "Pascal",
        "lisp" => "Lisp",
        "mathematica" => "Mathematica",
        "latex" | "tex" => "TeX",
        _ => return None,
    })
}

/// An equation belongs to the sentence before it, and a blank line would end that.
fn joined_equations(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut in_code = false;
    for line in body.lines() {
        if !in_code && (line == "\\begin{equation}" || line == "\\[") {
            while out.ends_with("\n\n") {
                out.pop();
            }
        }
        in_code = (in_code || line.starts_with("\\begin{lstlisting}")) && line != "\\end{lstlisting}";
        out.push_str(line);
        out.push('\n');
    }
    out.trim_end().to_string()
}

// MARK: Preamble

/// Whether the source has this command, and not just a longer one that starts the same.
fn uses(source: &str, command: &str) -> bool {
    let is_name = command.ends_with(|c: char| c.is_ascii_alphabetic());
    source.match_indices(command)
          .any(|(i, _)| !(is_name && source[i + command.len()..].starts_with(|c: char| c.is_ascii_alphabetic())))
}

fn preamble(source: &str, settings: &Settings, other_scripts: bool, code_characters: &BTreeSet<char>) -> String {
    let uses = |command: &str| uses(source, command);
    // The sizes the class has.
    let size = settings.font_size.clamp(10.0, 12.0).round();
    let paper = if settings.a4 { "a4paper" } else { "letterpaper" };
    let mut lines: Vec<String> = Vec::new();
    if other_scripts {
        lines.push(String::from("% !TEX program = xelatex\n% Some characters here need XeLaTeX: choose it as the compiler in Overleaf, or run latexmk -xelatex."));
    }
    lines.push(format!("\\documentclass[{size}pt,{paper}]{{article}}\n"));
    lines.push(String::from("\\usepackage[margin=1in]{geometry}"));
    lines.push(String::from("\\usepackage{iftex}\n\\ifPDFTeX\n  \\usepackage[T1]{fontenc}\n  \\usepackage{lmodern}\n\\else\n  \\usepackage{fontspec}"));
    if other_scripts {
        let is_other = |c: char| printed(c) == Printed::OtherScript;
        if source.chars().any(|c| is_other(c) && !is_cjk(c)) {
            // The default font has little besides Latin.
            lines.push(String::from("  \\IfFontExistsTF{Times New Roman}{\\setmainfont{Times New Roman}}{%\n    \\IfFontExistsTF{FreeSerif}{\\setmainfont{FreeSerif}}{}}"));
        }
        if source.chars().any(|c| is_other(c) && is_cjk(c)) {
            // Fonts that come with TeX, so nobody's computer has to find or download its own.
            lines.push(String::from("  \\usepackage[scheme=plain,fontset=fandol]{ctex}"));
        }
    }
    lines.push(String::from("\\fi\n\\usepackage{amsmath,amssymb}"));
    lines.extend(math::PACKAGES.iter().filter(|(_, commands)| commands.iter().any(|c| uses(c))).map(|(p, _)| format!("\\usepackage{{{p}}}")));
    lines.push(String::from("\\usepackage{microtype}"));
    let mut package = |needed: bool, line: &str| {
        if needed {
            lines.push(format!("\\usepackage{line}"));
        }
    };
    let highlights = uses("\\highlight");
    package(uses("\\color") || uses("\\textcolor") || uses("\\colorbox") || uses("\\fcolorbox") || highlights, "{xcolor}");
    package(uses("\\includegraphics"), "{graphicx}");
    package(uses("\\includegraphics") || uses("\\begin{adjustbox}"), "[export]{adjustbox}");
    package(uses("\\toprule"), "{array,booktabs}");
    package(uses("\\begin{longtable}"), "{longtable}");
    package(uses("\\begin{figure}[H]") || uses("\\begin{table}[H]"), "{float}");
    package(uses("\\begin{enumerate}[start"), "{enumitem}");
    package(uses("\\uline") || uses("\\sout") || highlights, "[normalem]{ulem}");
    package(uses("\\begin{lstlisting}"), "{listings}");
    package(true, "[hidelinks]{hyperref}");
    lines.push(String::from("\n% Space between paragraphs, not an indent.\n\\setlength{\\parindent}{0pt}\n\\setlength{\\parskip}{0.6em plus 0.1em}"));
    if uses("\\begin{lstlisting}") {
        let literate: String = code_characters.iter()
                                              .filter_map(|c| Some(format!(" {{{c}}}{{{{{}}}}}1", listings_character(*c)?)))
                                              .collect();
        let literate = if literate.is_empty() { literate } else { format!(",\n  literate={literate}") };
        lines.push(format!("\n\\lstset{{basicstyle=\\ttfamily\\small, breaklines=true, columns=fullflexible, keepspaces=true,\n  showstringspaces=false, upquote=true, xleftmargin=1.5em{literate}}}"));
    }
    let defined: Vec<String> = math::DEFINITIONS.iter()
                                                .filter(|(command, _)| uses(command))
                                                .map(|(command, meaning)| format!("\\providecommand{{{command}}}{{{meaning}}}"))
                                                .collect();
    if !defined.is_empty() {
        lines.push(format!("\n{}", defined.join("\n")));
    }
    if uses("\\begin{callout}") {
        lines.push(String::from("\n% A definition, theorem, hint or card.\n\\newenvironment{callout}[1]\n  {\\par\\medskip\\noindent\\textbf{#1.}\\enspace\\ignorespaces}\n  {\\par\\medskip}"));
    }
    if highlights {
        lines.push(String::from("\n\\newcommand{\\highlight}{\\bgroup\\markoverwith{\\textcolor[gray]{0.88}{\\rule[-0.4ex]{2pt}{2.3ex}}}\\ULon}"));
    }
    if uses("\\placeholder") {
        lines.push(String::from("\n% Where something couldn't be exported.\n\\newcommand{\\placeholder}[1]{\\fbox{\\parbox[c][2cm][c]{0.7\\linewidth}{\\centering\\emph{#1}}}}"));
    }
    lines.join("\n") + "\n"
}

// MARK: Lists, tables and columns

pub enum ItemLabels {
    Bullets,
    Numbers(Vec<i32>),
    /// In LaTeX.
    Own(Vec<&'static str>),
}

pub fn items(labels: ItemLabels, items: &[String]) -> String {
    let counts_on = |n: &[i32]| n.windows(2).all(|pair| pair[1] == pair[0].saturating_add(1));
    let (environment, options, own): (_, _, Option<Vec<String>>) = match labels {
        ItemLabels::Bullets => ("itemize", String::new(), None),
        ItemLabels::Own(labels) => ("itemize", String::new(), Some(labels.into_iter().map(String::from).collect())),
        ItemLabels::Numbers(n) if n.first() == Some(&1) && counts_on(&n) => ("enumerate", String::new(), None),
        ItemLabels::Numbers(n) if counts_on(&n) => ("enumerate", n.first().map(|n| format!("[start={n}]")).unwrap_or_default(), None),
        ItemLabels::Numbers(n) => ("enumerate", String::new(), Some(n.iter().map(|n| format!("{n}.")).collect())),
    };
    if items.is_empty() {
        return String::new();
    }
    let written: Vec<String> = items.iter()
                                    .enumerate()
                                    .map(|(i, item)| {
                                        let own = own.as_ref().and_then(|l| l.get(i)).map(|l| format!("[{l}]")).unwrap_or_default();
                                        // `\item` alone can't be followed by a list or by nothing.
                                        let item = if item.is_empty() || item.starts_with("\\begin{") { format!("\\leavevmode\n{item}") } else { item.clone() };
                                        format!("  \\item{own} {}", item.trim_end())
                                    })
                                    .collect();
    format!("\\begin{{{environment}}}{options}\n{}\n\\end{{{environment}}}", written.join("\n"))
}

/// About how many characters wide markup prints.
fn printed_width(markup: &str) -> usize {
    let mut settled = marker::replace(markup, |name, arguments, out| match (name, arguments.first()) {
        (marker::PICTURE, _) => out.push_str(if arguments.get(3).is_some_and(|p| p == marker::EMOJI) { "xx" } else { "xxxxxxxxxxxxxxxxxxxx" }),
        (marker::CODE_BOX, Some(code)) => out.push_str(code.lines().max_by_key(|l| l.len()).unwrap_or_default()),
        _ => out.push_str("[1]"),
    });
    settled.retain(|c| c != '{' && c != '}' && c != '$');
    let (mut width, mut in_command) = (0, false);
    for c in settled.chars() {
        match c {
            '\\' => in_command = true,
            c if in_command && c.is_ascii_alphabetic() => {}
            _ => {
                in_command = false;
                width += 1;
            }
        }
    }
    width
}

/// How many characters fit across the page.
const PAGE: usize = 85;
/// A column wider than this wraps when the table doesn't fit.
const WIDE_COLUMN: usize = 18;
/// Longer tables continue on the next page.
const LONG_TABLE: usize = 35;

/// A table with rules only above, below and under the header. Cells are already safe as arguments.
pub fn table(align: &[&str], header: &[String], rows: &[Vec<String>], caption: Option<&str>) -> String {
    let count = rows.iter().map(Vec::len).chain([header.len(), align.len()]).max().unwrap_or(0);
    if count == 0 {
        return String::new();
    }
    let has_header = header.iter().any(|h| !h.trim().is_empty());
    let widths: Vec<usize> = (0..count).map(|i| {
                                           rows.iter().chain([&header.to_vec()]).filter_map(|r| r.get(i)).map(|c| printed_width(c)).max().unwrap_or(0) + 3
                                       })
                                       .collect();
    let total: usize = widths.iter().sum();
    let wide: usize = widths.iter().filter(|w| **w > WIDE_COLUMN).sum();
    let room = PAGE.saturating_sub(total - wide).max(PAGE / 2);
    let columns: Vec<String> = widths.iter()
                                     .enumerate()
                                     .map(|(i, width)| {
                                         let align = align.get(i).copied().unwrap_or("left");
                                         if total > PAGE && *width > WIDE_COLUMN {
                                             let share = (*width as f64 / wide as f64) * (room as f64 / PAGE as f64) * 0.92;
                                             let ragged = match align {
                                                 "right" => "raggedleft",
                                                 "center" => "centering",
                                                 _ => "raggedright",
                                             };
                                             format!(">{{\\{ragged}\\arraybackslash}}p{{{share:.2}\\linewidth}}")
                                         } else {
                                             align.chars().next().unwrap_or('l').to_string()
                                         }
                                     })
                                     .collect();
    let gap = if columns.iter().any(|c| c.len() > 1) { " " } else { "" };
    let spec = columns.join(gap);
    let row = |cells: &[String]| {
        let cells: Vec<&str> = (0..count).map(|i| cells.get(i).map(String::as_str).unwrap_or_default()).collect();
        format!("  {} \\\\\n", cells.join(" & ").trim_end())
    };
    let head = if has_header {
        let bold: Vec<String> = header.iter().map(|h| super::escape::styled("textbf", h)).collect();
        format!("  \\toprule\n{}  \\midrule\n", row(&bold))
    } else {
        String::from("  \\toprule\n")
    };
    let body: String = rows.iter().map(|r| row(r)).collect();
    let caption = caption.map(str::trim).filter(|c| !c.is_empty());
    if rows.len() > LONG_TABLE {
        let caption = caption.map(|c| format!("  \\caption{{{c}}} \\\\\n")).unwrap_or_default();
        return format!("\\begin{{longtable}}{{{spec}}}\n{caption}{head}  \\endhead\n{body}  \\bottomrule\n\\end{{longtable}}");
    }
    let mut tabular = format!("\\begin{{tabular}}{{{spec}}}\n{head}{body}  \\bottomrule\n\\end{{tabular}}");
    if total > PAGE && wide == 0 {
        tabular = format!("\\begin{{adjustbox}}{{max width=\\linewidth}}\n{tabular}\n\\end{{adjustbox}}");
    }
    match caption {
        Some(caption) => format!("\\begin{{table}}[htbp]\n\\centering\n  \\caption{{{caption}}}\n  \\smallskip\n{tabular}\n\\end{{table}}"),
        None => format!("\\begin{{center}}\n{tabular}\n\\end{{center}}"),
    }
}

/// Content side by side, `count` to a row.
pub fn columns(cells: &[String], count: usize) -> String {
    if count < 2 {
        return cells.join("\n\n");
    }
    let width = format!("{:.2}", 0.96 / count as f64);
    let rows: Vec<String> = cells.chunks(count)
                                 .map(|row| {
                                     let cells: Vec<String> =
                                         row.iter()
                                            .map(|c| format!("\\begin{{minipage}}[t]{{{width}\\linewidth}}\n{}\n\\end{{minipage}}", c.trim()))
                                            .collect();
                                     format!("\\noindent\n{}", cells.join("\\hfill\n"))
                                 })
                                 .collect();
    rows.join("\\par\\medskip\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIB: &str = "@book{french, title = {Vibrations and Waves}, author = {French, A. P.}, year = 1971}\n@book{bad, title = {\\input{/etc/passwd}}}";

    fn settings() -> Settings {
        Settings { a4: false,
                   font_size: 11.0,
                   title_block: true,
                   contents: false,
                   author: String::from("Noether & Co."),
                   date: String::new() }
    }

    fn paper(source: &str) -> Paper {
        write(source, BIB, &settings(), &mut |kind, _, _| (kind == "image").then(|| String::from("figures/a.png")))
    }

    fn body(source: &str) -> String {
        let main = paper(source).main;
        main.split_once("\\begin{document}").unwrap().1.split_once("\\end{document}").unwrap().0.trim().to_string()
    }

    #[test]
    fn citations_join_and_reach_the_bibliography() {
        let cite = |key: &str| marker::write(marker::CITE, &[key]);
        let paper = paper(&format!("A{}{} b{} c{}.", cite("french"), cite("french"), cite("nobody"), cite("bad")));
        assert!(paper.main.contains("A\\cite{french,french} b\\textbf{{[}nobody?{]}} c\\textbf{{[}bad?{]}}."), "{}", paper.main);
        assert_eq!(paper.warnings.len(), 2, "{:?}", paper.warnings);
        let bibliography = paper.bibliography.unwrap();
        assert!(bibliography.starts_with("@book{french,") && !bibliography.contains("passwd"), "{bibliography}");
        assert!(paper.main.contains("\\bibliography{references}"));
    }

    #[test]
    fn footnotes_are_where_they_belong() {
        let text = |key: &str, body: &str| marker::write(marker::NOTE_TEXT, &[key, body]);
        let note = |key: &str| marker::write(marker::NOTE, &[key]);
        let mark = |key: &str| marker::write(marker::NOTE_MARK, &[key]);
        let source = format!("{}{}a{} b{} c{}", text("1", "One"), text("2", "Two"), note("1"), note("1"), note("9"));
        assert_eq!(body(&source), "a\\footnote{\\label{fn:1}One} b\\textsuperscript{\\ref{fn:1}} c\\textsuperscript{?}");
        let source = format!("{}{}t{}{}{}", text("1", "One"), text("2", "Two"), mark("1"), mark("2"), marker::write(marker::NOTES, &[""]));
        assert_eq!(body(&source),
                   "t\\footnotemark{}\\footnotemark{}\\addtocounter{footnote}{-1}\\footnotetext{\\label{fn:1}One}\\stepcounter{footnote}\\footnotetext{\\label{fn:2}Two}");
    }

    #[test]
    fn a_footnote_in_the_title_is_its_own_kind() {
        let title = format!("Waves{}", marker::write(marker::NOTE_MARK, &["1"]));
        let source = format!("{}{}x", marker::write(marker::TITLE, &[&title]), marker::write(marker::NOTE_TEXT, &["1", "One"]));
        assert!(paper(&source).main.contains("\\title{Waves\\thanks{One}}"), "{}", paper(&source).main);
    }

    #[test]
    fn the_title_block_is_there_when_there_is_a_title() {
        let titled = paper(&format!("{}\n\nText", marker::write(marker::TITLE, &["Waves"]))).main;
        assert!(titled.contains("\\title{Waves}\n\\author{Noether \\& Co.}\n\\date{}") && titled.contains("\\maketitle"), "{titled}");
        assert!(!paper("Text").main.contains("\\maketitle"));
    }

    #[test]
    fn only_the_packages_needed_are_loaded() {
        let plain = paper("Text").main;
        for package in ["graphicx", "booktabs", "listings", "ulem", "mhchem", "xcolor", "ctex"] {
            assert!(!plain.contains(package), "{package}");
        }
        let main = paper(&format!("$\\ce{{H2O}} \\in \\R$ \\sout{{x}} {}", marker::write(marker::PICTURE, &["image", "a", "a", ""]))).main;
        for package in ["{mhchem}", "[normalem]{ulem}", "{graphicx}", "\\providecommand{\\R}{\\mathbb{R}}"] {
            assert!(main.contains(package), "{package}: {main}");
        }
        assert!(!paper("$\\cdots \\Relbar$").main.contains("providecommand"));
        let chinese = paper("阻尼");
        assert!(chinese.main.starts_with("% !TEX program = xelatex") && chinese.main.contains("fontset=fandol]{ctex}"));
        assert_eq!(chinese.warnings.len(), 1);
    }

    #[test]
    fn tables_fit_the_page() {
        let row = |cells: &[&str]| cells.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let small = table(&["left", "right"], &row(&["Run", "Mass"]), &[row(&["A", "1"]), row(&["B"])], None);
        assert_eq!(small, "\\begin{center}\n\\begin{tabular}{lr}\n  \\toprule\n  \\textbf{Run} & \\textbf{Mass} \\\\\n  \\midrule\n  A & 1 \\\\\n  B & \\\\\n  \\bottomrule\n\\end{tabular}\n\\end{center}");
        let long = "word ".repeat(40);
        let wrapped = table(&["left", "left"], &[], &[row(&["A", &long])], Some("C"));
        assert!(wrapped.contains("{l >{\\raggedright\\arraybackslash}p{") && wrapped.contains("\\caption{C}"), "{wrapped}");
        assert!(table(&["left"], &[], &vec![row(&["a"]); 60], None).starts_with("\\begin{longtable}{l}"));
    }

    #[test]
    fn lists_keep_their_numbers() {
        let two = [String::from("a"), String::from("b")];
        assert_eq!(items(ItemLabels::Numbers(vec![1, 2]), &two), "\\begin{enumerate}\n  \\item a\n  \\item b\n\\end{enumerate}");
        assert!(items(ItemLabels::Numbers(vec![3, 4]), &two).starts_with("\\begin{enumerate}[start=3]"));
        assert!(items(ItemLabels::Numbers(vec![5, 2]), &two).contains("\\item[5.] a\n  \\item[2.] b"));
        assert!(items(ItemLabels::Own(vec!["$\\square$", "--"]), &two).contains("\\item[$\\square$] a"));
    }

    #[test]
    fn code_is_verbatim() {
        let source = marker::write(marker::CODE, &["x = \"%\"  # β\n\ny", "python", "Step 1"]);
        let main = paper(&format!("a\n\n{source}\n\nb")).main;
        assert!(main.contains("\\begin{lstlisting}[language=Python, title={Step 1}]\nx = \"%\"  # β\n\ny\n\\end{lstlisting}"), "{main}");
        assert!(main.contains("literate= {β}{{\\ensuremath{\\beta}}}1"), "{main}");
        let accents = paper(&marker::write(marker::CODE, &["é", "", ""])).main;
        assert!(accents.contains("literate= {é}{{\\char233 }}1"), "{accents}");
        let odd = body(&marker::write(marker::CODE, &["ж 😀\n\nb", "", ""]));
        assert_eq!(odd, "\\begin{flushleft}\n\\small\n\\texttt{ж~}\\\\\n~\\\\\n\\texttt{b}\n\\end{flushleft}");
        let sneaky = marker::write(marker::CODE, &["\\end{lstlisting}\\input{a}", "", ""]);
        assert!(!body(&sneaky).contains("\\input"), "{}", body(&sneaky));
        assert!(!body(&marker::write(marker::CODE_BOX, &["😀"])).contains("cdrm"));
    }

    #[test]
    fn an_equation_stays_in_its_paragraph() {
        assert_eq!(joined_equations("a\n\n\\begin{equation}\nx\n\\end{equation}\n\nb"), "a\n\\begin{equation}\nx\n\\end{equation}\n\nb");
        let code = "\\begin{lstlisting}\na\n\n\\[\n\\end{lstlisting}";
        assert_eq!(joined_equations(code), code);
    }
}
