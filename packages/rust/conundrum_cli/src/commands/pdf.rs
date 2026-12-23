//! `cdrm pdf`: a note typeset as a paper.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::typst::render_pdf::{PdfSettings, TypstFile, render_pdf, typst_assets},
};

pub struct PdfArgs<'a> {
    pub note: &'a Path,
    /// Beside the note when not given.
    pub output: Option<&'a Path>,
    pub bibliography: Option<&'a Path>,
    pub style: Option<&'a Path>,
    pub settings: PdfSettings,
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("Couldn't read {}", path.display()))
}

/// Writes the PDF, and prints where it is and what came out differently from the note.
pub fn write_pdf(args: PdfArgs) -> Result<()> {
    crate::note_datasets::register_datasets_near(args.note);
    crate::module_providers::use_modules_near(args.note);
    let options = ParseConundrumOptions { content: read(args.note)?,
                                          target: ConundrumCompileTarget::Typst,
                                          trusted: true,
                                          ..Default::default() };
    let compiled = run_conundrum(options.for_path(args.note))
        .map_err(|e| anyhow!("Conundrum couldn't compile {}: {:?}", args.note.display(), e))?;

    // Images beside the note. Anything else needs an app to draw it, and prints as a labeled box.
    let folder = args.note.parent().unwrap_or(Path::new("."));
    let files = typst_assets(&compiled.content).into_iter()
                                               .filter(|asset| asset.kind == "image")
                                               .filter_map(|asset| {
                                                   let data = std::fs::read(folder.join(&asset.reference)).ok()?;
                                                   Some(TypstFile { asset, data })
                                               })
                                               .collect();
    let bibliography = args.bibliography.map(read).transpose()?.unwrap_or_default();
    let pdf = render_pdf(&compiled.content, files, &bibliography, args.style.map(read).transpose()?, args.settings)?;

    let output: PathBuf = args.output.map(Path::to_path_buf).unwrap_or_else(|| args.note.with_extension("pdf"));
    std::fs::write(&output, pdf.data).with_context(|| format!("Couldn't write {}", output.display()))?;
    println!("{}", output.display());
    for warning in compiled.warnings.iter().map(|w| w.msg.clone()).chain(pdf.warnings) {
        eprintln!("Note: {warning}");
    }
    Ok(())
}
