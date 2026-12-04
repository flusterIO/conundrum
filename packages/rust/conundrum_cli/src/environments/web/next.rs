use conundrum_lang::ecosystem::glue::conundrum_web_types::{
    blog_config::BlogStorage,
    builder_output::next::{BlogFileSummary, NextJsConundrumOutput},
    conundrum_web_builder::ConundrumWebProjectBuilder,
};
use conundrum_config::ecosystem::project::project_config::ProjectConfig;
use rayon::iter::IntoParallelRefIterator;
use rayon::prelude::*;
use std::path::Path;

use crate::{
    environments::web::sqlite::write_sqlite_output,
    errors::{ConundrumCliError, ConundrumCliResult},
    models::conundrum_file::ConundrumFile,
};

/// Writes the compiled notes to `source.output.path` in the format `blog.storage` picks. A
/// directory gets a `cdrm_output.json` or `cdrm_output.db` inside it.
pub fn write_next_output(files: Vec<BlogFileSummary>, opts: &ProjectConfig) -> ConundrumCliResult<()> {
    if opts.build_target != ConundrumWebProjectBuilder::Next {
        return Err(ConundrumCliError::NotImplemented);
    }
    let mut blog = opts.blog.clone();
    blog.title = blog.title.or_else(|| Some(opts.name.clone()));
    blog.description = blog.description.or_else(|| Some(opts.desc.clone()));

    let p = Path::new(&opts.source.output.path);
    let out = if p.is_dir() {
        p.join(format!("cdrm_output.{}", blog.storage.extension()))
    } else {
        p.to_path_buf()
    };
    let fs_error = |e: std::io::Error| {
        eprintln!("Error: {:#?}", e);
        ConundrumCliError::FsError(out.display().to_string())
    };

    let storage = blog.storage;
    match storage {
        BlogStorage::Sqlite => write_sqlite_output(&files, &blog, &out),
        BlogStorage::Json => {
            let s = serde_json::to_string(&NextJsConundrumOutput { files, blog }).map_err(|e| {
                                                                                    eprintln!("Error: {:#?}", e);
                                                                                    ConundrumCliError::SerializationError
                                                                                })?;
            if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).map_err(fs_error)?;
            }
            std::fs::write(&out, s).map_err(fs_error)
        }
    }
}
