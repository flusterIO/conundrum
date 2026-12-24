//! Typesets a note compiled for the Typst target as a PDF.
//!
//! Typst can read only what it's given here: there's no file system, network or package download,
//! so a note someone shared can't reach anything else.
//!
//! Typst stops at the first error, and one odd equation shouldn't cost someone their export. The
//! whole note is tried first, which is all most notes need. Only if that fails is each equation,
//! picture and citation style tried alone, and the ones that don't work replaced.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{Arc, OnceLock},
};

use serde::{Deserialize, Serialize};
use serde_json::json;
use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime},
    layout::PagedDocument,
    syntax::{
        FileId, Source, SyntaxNode, VirtualPath,
        ast::{self, AstNode},
    },
    text::{Font, FontBook},
    utils::LazyHash,
};
use typst_kit::fonts::{FontSearcher, Fonts};

use crate::output::typst::{escape::string, typst_target::TEMPLATE_PATH};

const TEMPLATE_FILES: [(&str, &str); 6] =
    [("conundrum.typ", include_str!("../../embedded/typst/conundrum.typ")),
     ("mitex/lib.typ", include_str!("../../embedded/typst/mitex/lib.typ")),
     ("mitex/mitex.typ", include_str!("../../embedded/typst/mitex/mitex.typ")),
     ("mitex/specs/mod.typ", include_str!("../../embedded/typst/mitex/specs/mod.typ")),
     ("mitex/specs/prelude.typ", include_str!("../../embedded/typst/mitex/specs/prelude.typ")),
     ("mitex/specs/latex/standard.typ", include_str!("../../embedded/typst/mitex/specs/latex/standard.typ"))];
const MITEX_WASM: &[u8] = include_bytes!("../../embedded/typst/mitex/mitex.wasm");
const MITEX_LICENSE: &str = include_str!("../../embedded/typst/mitex/LICENSE");

/// The style used when none is given, or the one given can't be read.
const FALLBACK_STYLE: &str = "ieee";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum PdfPaperSize {
    #[serde(rename = "us-letter")]
    Letter,
    #[serde(rename = "a4")]
    A4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct PdfSettings {
    pub paper: PdfPaperSize,
    /// In points.
    pub font_size: f64,
    /// The author and date below the title.
    pub title_block: bool,
    /// A table of contents, for notes without a `<Toc />` of their own.
    pub contents: bool,
    /// Left out while empty.
    pub author: String,
    /// As it's printed. Left out while empty.
    pub date: String,
}

impl Default for PdfSettings {
    fn default() -> Self {
        Self { paper: PdfPaperSize::Letter,
               font_size: 11.0,
               title_block: true,
               contents: false,
               author: String::new(),
               date: String::new() }
    }
}

/// Something the PDF shows that Conundrum doesn't have: a picture from the library, or one the host
/// takes of its web view.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct TypstAsset {
    /// `image`, `paper`, `pdf`, `plot`, `mermaid`, `network`, `model` or `kanban`.
    pub kind: String,
    /// What identifies it: an image's `src`, a plot's DOM id, a diagram's source.
    pub reference: String,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct TypstFile {
    pub asset: TypstAsset,
    /// A PNG, JPEG, GIF, WebP, SVG or PDF.
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct PdfResult {
    pub data: Vec<u8>,
    /// What came out differently from the note, in words for the person exporting it.
    pub warnings: Vec<String>,
}

/// A file of a [`TypstProject`] or LaTeX project.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct TypstProjectFile {
    /// From the project's folder, with `/` between names.
    pub path: String,
    pub data: Vec<u8>,
}

/// A note as Typst files that make the same PDF anywhere Typst runs.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct TypstProject {
    /// `main.typ`, the note, and everything it needs in `conundrum/`.
    pub files: Vec<TypstProjectFile>,
    /// What came out differently from the note, in words for the person exporting it.
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, thiserror::Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum PdfError {
    #[error("This note couldn't be made into a PDF: {details}")]
    Typesetting { details: String },
}

/// The pictures a compiled note needs, each once. Give them to [`render_pdf`]; any left out print
/// as a labeled box.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn typst_assets(source: &str) -> Vec<TypstAsset> {
    let mut assets: Vec<TypstAsset> = Vec::new();
    for call in calls(source, "cdrm-image") {
        if let [kind, reference, ..] = call.as_slice() {
            let asset = TypstAsset { kind: kind.clone(),
                                     reference: reference.clone() };
            if !assets.contains(&asset) {
                assets.push(asset);
            }
        }
    }
    assets
}

/// Makes the PDF from a note compiled for the Typst target.
///
/// `bibliography` is BibTeX, and `style` a CSL file's text; IEEE when `None`.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn render_pdf(source: &str,
                  files: Vec<TypstFile>,
                  bibliography: &str,
                  style: Option<String>,
                  settings: PdfSettings)
                  -> Result<PdfResult, PdfError> {
    let (_, document, warnings) = typeset_paper(source, files, bibliography, style, settings)?;
    let data = typst_pdf::pdf(&document, &Default::default())
        .map_err(|errors| PdfError::Typesetting { details: messages(&errors) })?;
    // Typst remembers earlier work, which makes a live preview fast. Forget what's no longer used.
    typst::comemo::evict(10);
    Ok(PdfResult { data, warnings })
}

/// The files behind the PDF [`render_pdf`] makes, for editing the Typst by hand. They're typeset
/// first, so what Typst can't read is already replaced and the project compiles as it is.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn typst_project(source: &str,
                     files: Vec<TypstFile>,
                     bibliography: &str,
                     style: Option<String>,
                     settings: PdfSettings)
                     -> Result<TypstProject, PdfError> {
    let (paper, _, warnings) = typeset_paper(source, files, bibliography, style, settings)?;
    typst::comemo::evict(10);
    // Relative, so the project works in any folder of a bigger one.
    let main = source.replacen(&string(TEMPLATE_PATH), &string(TEMPLATE_PATH.trim_start_matches('/')), 1);
    let mut project = vec![TypstProjectFile { path: String::from("main.typ"),
                                              data: main.into_bytes() }];
    let template = TEMPLATE_FILES.iter().map(|(path, text)| (path.to_string(), text.as_bytes().to_vec()));
    let license = (String::from("mitex/LICENSE"), MITEX_LICENSE.as_bytes().to_vec());
    let support = paper.support_files().into_iter().map(|(path, data)| (path, data.to_vec()));
    project.extend(template.chain([license]).chain(support).map(|(path, data)| {
                                                               TypstProjectFile { path: format!("conundrum/{path}"),
                                                                                  data }
                                                           }));
    Ok(TypstProject { files: project,
                      warnings })
}

/// Typesets the note, replacing what doesn't work.
fn typeset_paper(source: &str,
                 files: Vec<TypstFile>,
                 bibliography: &str,
                 style: Option<String>,
                 settings: PdfSettings)
                 -> Result<(Paper, PagedDocument, Vec<String>), PdfError> {
    let mut warnings = Vec::new();
    let mut paper = Paper::new(source, files, bibliography, style, settings, &mut warnings);
    let document = match paper.typeset(source) {
        Ok(document) => document,
        Err(_) => {
            paper.replace_broken(source, &mut warnings);
            paper.typeset(source).map_err(|details| PdfError::Typesetting { details })?
        }
    };
    Ok((paper, document, warnings))
}

/// A PDF of one drawing, as big as the drawing. `files` are the pictures it shows.
pub(crate) fn draw(markup: &str, files: Vec<TypstFile>, font_size: f64) -> Result<Vec<u8>, String> {
    let settings = PdfSettings { font_size,
                                 ..Default::default() };
    let source = format!("#import {}: *\n#set page(width: auto, height: auto, margin: 1pt)\n#set text(font: \"New Computer Modern\", size: {font_size}pt)\n{markup}",
                         string(TEMPLATE_PATH));
    let document = Paper::new(&source, files, "", None, settings, &mut Vec::new()).typeset(&source)?;
    typst_pdf::pdf(&document, &Default::default()).map_err(|errors| messages(&errors))
}

/// Forgets the earlier work Typst no longer uses.
pub(crate) fn forget_old_work() {
    typst::comemo::evict(10);
}

fn messages(errors: &[typst::diag::SourceDiagnostic]) -> String {
    errors.iter().map(|e| e.message.to_string()).collect::<Vec<String>>().join("; ")
}

fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// Everything `conundrum.typ` reads besides the note.
struct Paper {
    settings: PdfSettings,
    /// The citation keys that are both used and in the bibliography.
    citations: BTreeSet<String>,
    bibliography: String,
    style: Option<String>,
    files: BTreeMap<TypstAsset, Bytes>,
    /// Equations Typst can't typeset, with their drawing if there is one.
    broken_math: BTreeMap<String, Option<String>>,
}

impl Paper {
    fn new(source: &str,
           files: Vec<TypstFile>,
           bibliography: &str,
           style: Option<String>,
           settings: PdfSettings,
           warnings: &mut Vec<String>)
           -> Self {
        let used: BTreeSet<String> = first_strings(source, "cdrm-cite");
        let entries = readable_entries(bibliography);
        let (citations, missing): (BTreeSet<String>, BTreeSet<String>) =
            used.into_iter().partition(|key| entries.contains_key(key));
        for key in missing {
            warnings.push(format!("No source could be read for the citation “{key}”"));
        }
        // Only the sources cited, so an odd entry elsewhere in the library can't matter.
        let bibliography = citations.iter().filter_map(|key| entries.get(key)).cloned().collect::<Vec<_>>().join("\n\n");
        Self { settings,
               citations,
               bibliography,
               style,
               files: files.into_iter().map(|f| (f.asset, Bytes::new(f.data))).collect(),
               broken_math: BTreeMap::new() }
    }

    fn typeset(&self, source: &str) -> Result<PagedDocument, String> {
        typst::compile::<PagedDocument>(&PaperWorld::new(self, source)).output.map_err(|errors| messages(&errors))
    }

    /// Whether these work together in a document of their own.
    fn works(&self, calls: &[String]) -> bool {
        self.typeset(&format!("#import {}: *\n{}", string(TEMPLATE_PATH), calls.join("\n\n"))).is_ok()
    }

    /// The items that don't work, found by halving, since nearly all do.
    fn broken<T: Clone>(&self, items: &[T], call: &impl Fn(&T) -> String) -> Vec<T> {
        if items.is_empty() || self.works(&items.iter().map(call).collect::<Vec<_>>()) {
            return Vec::new();
        }
        if items.len() == 1 {
            return items.to_vec();
        }
        let (a, b) = items.split_at(items.len() / 2);
        [self.broken(a, call), self.broken(b, call)].concat()
    }

    fn replace_broken(&mut self, source: &str, warnings: &mut Vec<String>) {
        let equations: Vec<String> = first_strings(source, "cdrm-math").into_iter().collect();
        let broken = self.broken(&equations, &|latex| format!("#cdrm-math({}, block: true);", string(latex)));
        self.broken_math = broken.into_iter().map(|latex| (latex.clone(), draw_equation(&latex))).collect();
        // A drawing Typst can't read is no better than the equation.
        let drawn: Vec<String> = self.broken_math.iter().filter(|(_, svg)| svg.is_some()).map(|(l, _)| l.clone()).collect();
        for latex in self.broken(&drawn, &|latex| format!("#cdrm-math({});", string(latex))) {
            self.broken_math.insert(latex, None);
        }
        let as_text = self.broken_math.values().filter(|svg| svg.is_none()).count();
        let as_image = self.broken_math.len() - as_text;
        if as_image > 0 {
            warnings.push(format!("{} shown as an image", count(as_image, "equation is", "equations are")));
        }
        if as_text > 0 {
            warnings.push(format!("{} shown as LaTeX", count(as_text, "equation is", "equations are")));
        }

        let assets: Vec<TypstAsset> = self.files.keys().cloned().collect();
        let broken = self.broken(&assets, &|a| {
                             format!("#cdrm-image({}, {});", string(&a.kind), string(&a.reference))
                         });
        if !broken.is_empty() {
            warnings.push(format!("{} be read", count(broken.len(), "picture couldn't", "pictures couldn't")));
        }
        broken.iter().for_each(|asset| {
                         self.files.remove(asset);
                     });

        // `cdrm-paper` adds the reference list.
        let cites: Vec<String> = self.citations.iter().map(|key| format!("#cdrm-cite({});", string(key))).collect();
        let list = |cites: &[String]| [&[String::from("#show: cdrm-paper")], cites].concat();
        if !cites.is_empty() && self.style.is_some() && !self.works(&list(&cites)) {
            self.style = None;
            warnings.push(String::from("The citation style couldn't be used, so citations are in IEEE style"));
        }
    }

    fn file_name(index: usize) -> String {
        format!("{index}")
    }

    /// What the template reads, by path from its folder.
    fn support_files(&self) -> Vec<(String, Bytes)> {
        let mut files: Vec<(String, Bytes)> = self.files
                                                  .values()
                                                  .enumerate()
                                                  .map(|(i, data)| (format!("files/{}", Self::file_name(i)), data.clone()))
                                                  .collect();
        files.push((String::from("context.json"), Bytes::from_string(self.context())));
        files.push((String::from("mitex/mitex.wasm"), Bytes::new(MITEX_WASM)));
        files.push((String::from("references.bib"), Bytes::from_string(self.bibliography.clone())));
        if let Some(style) = &self.style {
            files.push((String::from("style.csl"), Bytes::from_string(style.clone())));
        }
        files
    }

    fn context(&self) -> String {
        let files: HashMap<String, String> = self.files
                                                 .keys()
                                                 .enumerate()
                                                 .map(|(i, a)| (format!("{}:{}", a.kind, a.reference), Self::file_name(i)))
                                                 .collect();
        let has_references = !self.citations.is_empty();
        json!({
            "settings": {
                "paper": self.settings.paper,
                // As text: a crate in the workspace turns on serde_json's `arbitrary_precision`, and
                // with it Typst reads every JSON number as a dictionary.
                "font_size": self.settings.font_size.to_string(),
                "title_block": self.settings.title_block,
                "contents": self.settings.contents,
                "author": self.settings.author,
                "date": self.settings.date,
            },
            "citations": self.citations,
            "bibliography": has_references.then_some("references.bib"),
            "style": if self.style.is_some() { "style.csl" } else { FALLBACK_STYLE },
            "files": files,
            "broken_math": self.broken_math,
        }).to_string()
    }
}

/// A bibliography's entries by key, without any Typst couldn't read. The first wins when a key is
/// used twice, which Typst wouldn't accept.
fn readable_entries(bibliography: &str) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    let (definitions, sources): (Vec<&str>, Vec<&str>) = split_entries(bibliography).into_iter().partition(|entry| {
        let kind = entry.trim_start_matches('@').trim_start().to_lowercase();
        ["string", "preamble", "comment"].iter().any(|k| kind.starts_with(k))
    });
    let definitions: String =
        definitions.into_iter().filter(|d| d.to_lowercase().contains("string")).collect::<Vec<_>>().join("\n");
    for source in sources {
        let entry = format!("{definitions}\n{source}");
        let Ok(library) = hayagriva::io::from_biblatex_str(&entry) else { continue };
        for key in library.keys() {
            entries.entry(key.to_string()).or_insert_with(|| entry.clone());
        }
    }
    entries
}

/// Each `@kind{…}` in a BibTeX file, as written.
fn split_entries(bibliography: &str) -> Vec<&str> {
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

/// An equation as an SVG of outlines, which needs no fonts to show.
fn draw_equation(latex: &str) -> Option<String> {
    let nodes = ratex_parser::parse(latex).ok()?;
    let list = ratex_layout::to_display_list(&ratex_layout::layout(&nodes, &ratex_layout::LayoutOptions::default()));
    let options = ratex_svg::SvgOptions { font_size: 11.0,
                                          padding: 1.0,
                                          stroke_width: 0.4,
                                          embed_glyphs: true,
                                          ..Default::default() };
    Some(ratex_svg::render_to_svg_with_color_syntax(&list, &options, ratex_svg::SvgColorSyntax::Rgb))
}

// MARK: Reading the source

/// The leading string arguments of every call to `function` in the source, wherever it's nested.
fn calls(source: &str, function: &str) -> Vec<Vec<String>> {
    fn walk(node: &SyntaxNode, function: &str, out: &mut Vec<Vec<String>>) {
        if let Some(call) = node.cast::<ast::FuncCall>() {
            if matches!(call.callee(), ast::Expr::Ident(name) if name.as_str() == function) {
                out.push(call.args()
                             .items()
                             .map_while(|arg| match arg {
                                 ast::Arg::Pos(ast::Expr::Str(s)) => Some(s.get().to_string()),
                                 _ => None,
                             })
                             .collect());
            }
        }
        node.children().for_each(|child| walk(child, function, out));
    }
    let mut out = Vec::new();
    walk(&typst::syntax::parse(source), function, &mut out);
    out
}

fn first_strings(source: &str, function: &str) -> BTreeSet<String> {
    calls(source, function).into_iter().filter_map(|args| args.into_iter().next()).collect()
}

// MARK: Typst's world

/// The fonts built in, and the system's for the scripts and emoji those don't have. Searching takes
/// a while, so it's done once.
fn fonts() -> &'static (LazyHash<FontBook>, Fonts) {
    static FONTS: OnceLock<(LazyHash<FontBook>, Fonts)> = OnceLock::new();
    FONTS.get_or_init(|| {
             let fonts = FontSearcher::new().include_system_fonts(true).search();
             (LazyHash::new(fonts.book.clone()), fonts)
         })
}

fn library() -> &'static LazyHash<Library> {
    static LIBRARY: OnceLock<LazyHash<Library>> = OnceLock::new();
    LIBRARY.get_or_init(|| LazyHash::new(Library::default()))
}

fn template_sources() -> &'static HashMap<FileId, Source> {
    static SOURCES: OnceLock<HashMap<FileId, Source>> = OnceLock::new();
    SOURCES.get_or_init(|| {
               TEMPLATE_FILES.iter()
                             .map(|(path, text)| (template_id(path), Source::new(template_id(path), text.to_string())))
                             .collect()
           })
}

fn template_id(path: &str) -> FileId {
    FileId::new(None, VirtualPath::new(format!("/conundrum/{path}")))
}

struct PaperWorld {
    main: Source,
    files: Arc<HashMap<FileId, Bytes>>,
}

impl PaperWorld {
    fn new(paper: &Paper, source: &str) -> Self {
        let files: HashMap<FileId, Bytes> =
            paper.support_files().into_iter().map(|(path, data)| (template_id(&path), data)).collect();
        Self { main: Source::new(FileId::new(None, VirtualPath::new("/note.typ")), source.to_string()),
               files: Arc::new(files) }
    }
}

impl World for PaperWorld {
    fn library(&self) -> &LazyHash<Library> {
        library()
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &fonts().0
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            return Ok(self.main.clone());
        }
        template_sources().get(&id)
                          .cloned()
                          .ok_or_else(|| FileError::NotFound(id.vpath().as_rootless_path().to_path_buf()))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .get(&id)
            .cloned()
            .ok_or_else(|| FileError::NotFound(id.vpath().as_rootless_path().to_path_buf()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        fonts().1.fonts.get(index)?.get()
    }

    /// Unknown on purpose: the same note should always make the same PDF.
    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        None
    }
}
