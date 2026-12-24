//! The LaTeX project of a note compiled for the LaTeX target: `main.tex`, `references.bib` and the
//! pictures, ready for Overleaf or `latexmk`.
//!
//! LaTeX takes PNG, JPEG and PDF pictures. Typst draws the charts, and turns anything else into a PDF.

use std::collections::{HashMap, HashSet};

use super::{
    marker,
    project::{Settings, write},
};
use crate::output::typst::{
    escape::string,
    render_pdf::{PdfPaperSize, PdfSettings, TypstAsset, TypstFile, TypstProjectFile, draw, forget_old_work},
};

/// A note as LaTeX files.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct LatexProject {
    /// `main.tex`, `references.bib` when it cites something, and its pictures in `figures/`.
    pub files: Vec<TypstProjectFile>,
    /// What came out differently from the note, in words for the person exporting it.
    pub warnings: Vec<String>,
}

/// The pictures a compiled note needs from the host, each once. Give them to [`latex_project`]; any
/// left out print as a labeled box.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn latex_assets(source: &str) -> Vec<TypstAsset> {
    let mut assets: Vec<TypstAsset> = Vec::new();
    for source in with_nested(source) {
        for picture in marker::all(&source, marker::PICTURE) {
            if let [kind, reference, ..] = picture.as_slice() {
                let asset = TypstAsset { kind: kind.clone(),
                                         reference: reference.clone() };
                if kind != marker::DRAWING && !assets.contains(&asset) {
                    assets.push(asset);
                }
            }
        }
    }
    assets
}

/// The keys a compiled note cites, each once, for finding its sources.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn latex_citations(source: &str) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for key in with_nested(source).iter().flat_map(|s| marker::all(s, marker::CITE)).flatten() {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

/// The source, and what its title and footnotes hold.
fn with_nested(source: &str) -> Vec<String> {
    let nested = [marker::TITLE, marker::NOTE_TEXT].into_iter()
                                                   .flat_map(|name| marker::all(source, name))
                                                   .filter_map(|mut arguments| arguments.pop());
    std::iter::once(source.to_string()).chain(nested).collect()
}

/// The files of the LaTeX project, from a note compiled for the LaTeX target. `bibliography` is
/// BibTeX.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn latex_project(source: &str, files: Vec<TypstFile>, bibliography: &str, settings: PdfSettings) -> LatexProject {
    let mut pictures = Pictures { given: files.into_iter().map(|f| ((f.asset.kind, f.asset.reference), f.data)).collect(),
                                  font_size: settings.font_size,
                                  paths: HashMap::new(),
                                  names: HashSet::new(),
                                  written: Vec::new(),
                                  unreadable: 0 };
    let settings = Settings { a4: settings.paper == PdfPaperSize::A4,
                              font_size: settings.font_size,
                              title_block: settings.title_block,
                              contents: settings.contents,
                              author: settings.author,
                              date: settings.date };
    let paper = write(source, bibliography, &settings, &mut |kind, reference, name| pictures.path(kind, reference, name));
    forget_old_work();

    let mut warnings = paper.warnings;
    match pictures.unreadable {
        0 => {}
        1 => warnings.push(String::from("1 picture couldn't be read")),
        n => warnings.push(format!("{n} pictures couldn't be read")),
    }
    let text = |path: &str, text: String| TypstProjectFile { path: path.to_string(),
                                                             data: text.into_bytes() };
    let mut files = vec![text("main.tex", paper.main)];
    files.extend(paper.bibliography.map(|b| text("references.bib", b)));
    files.extend(pictures.written);
    LatexProject { files, warnings }
}

struct Pictures {
    given: HashMap<(String, String), Vec<u8>>,
    font_size: f64,
    /// Where each picture is, or `None` for one that can't be shown.
    paths: HashMap<(String, String), Option<String>>,
    names: HashSet<String>,
    written: Vec<TypstProjectFile>,
    unreadable: usize,
}

impl Pictures {
    fn path(&mut self, kind: &str, reference: &str, name: &str) -> Option<String> {
        let key = (kind.to_string(), reference.to_string());
        if let Some(path) = self.paths.get(&key) {
            return path.clone();
        }
        let path = match self.data(&key) {
            Some(Ok((data, extension))) => {
                let path = format!("figures/{}.{extension}", self.file_name(kind, reference, name));
                self.written.push(TypstProjectFile { path: path.clone(),
                                                     data });
                Some(path)
            }
            Some(Err(_)) => {
                self.unreadable += 1;
                None
            }
            // The host has already said what it couldn't provide.
            None => None,
        };
        self.paths.insert(key, path.clone());
        path
    }

    fn data(&self, key: &(String, String)) -> Option<Result<(Vec<u8>, &'static str), String>> {
        let (kind, reference) = key;
        if kind == marker::DRAWING {
            return Some(draw(reference, Vec::new(), self.font_size).map(|data| (data, "pdf")));
        }
        let data = self.given.get(key)?;
        if let Some(extension) = latex_format(data) {
            return Some(Ok((data.clone(), extension)));
        }
        let file = TypstFile { asset: TypstAsset { kind: kind.clone(),
                                                   reference: reference.clone() },
                               data: data.clone() };
        let markup = format!("#cdrm-image({}, {});", string(kind), string(reference));
        Some(draw(&markup, vec![file], self.font_size).map(|data| (data, "pdf")))
    }

    /// A name that says what the picture is, since people see these files: `damped-wave`, `plot-2`.
    fn file_name(&mut self, kind: &str, reference: &str, name: &str) -> String {
        let from = match kind {
            "image" => reference.rsplit('/').next().and_then(|f| f.split('.').next()).unwrap_or(name),
            // An emoji's name is `:tada:`. A chart's is a sentence about it.
            marker::DRAWING if name.starts_with(':') => name,
            marker::DRAWING => "chart",
            kind => kind,
        };
        let words: Vec<String> = from.split(|c: char| !c.is_ascii_alphanumeric())
                                     .filter(|w| !w.is_empty())
                                     .map(str::to_lowercase)
                                     .collect();
        let mut base: String = words.join("-").chars().take(40).collect();
        if base.is_empty() {
            base = if kind == marker::DRAWING { String::from("drawing") } else { String::from("picture") };
        }
        let mut unique = base.clone();
        let mut number = 1;
        while !self.names.insert(unique.clone()) {
            number += 1;
            unique = format!("{base}-{number}");
        }
        unique
    }
}

/// The file extension of a picture LaTeX can read.
fn latex_format(data: &[u8]) -> Option<&'static str> {
    [(&b"\x89PNG"[..], "png"), (&b"\xff\xd8\xff"[..], "jpg"), (&b"%PDF"[..], "pdf")].into_iter()
                                                                                       .find(|(start, _)| data.starts_with(start))
                                                                                       .map(|(_, extension)| extension)
}
