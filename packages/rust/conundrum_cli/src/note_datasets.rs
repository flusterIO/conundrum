//! Makes the CSV and TSV files next to a note available to it as datasets, by file name:
//! `results.csv` is `data="results"`.

use std::path::Path;

use conundrum_lang::ecosystem::datasets::{dataset::Dataset, dataset_registry::register_dataset};

/// Registers every `.csv` and `.tsv` file in the note's folder. Files that can't be read are
/// skipped with a warning.
pub fn register_datasets_near(note: &Path) {
    if let Some(dir) = note.parent() {
        register_datasets_in(dir, false);
    }
}

/// Registers every `.csv` and `.tsv` file in `dir`, and in its subfolders when `recursive`
/// (skipping hidden folders and `node_modules`), for compiling a whole project.
pub fn register_datasets_in(dir: &Path, recursive: bool) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let hidden = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.') || n == "node_modules");
            if recursive && !hidden {
                register_datasets_in(&path, true);
            }
            continue;
        }
        let delimiter = match path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
            Some("csv") => b',',
            Some("tsv") => b'\t',
            _ => continue,
        };
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        match std::fs::read_to_string(&path).map_err(|e| e.to_string())
                                            .and_then(|text| {
                                                Dataset::from_delimited(name, &text, delimiter).map_err(|e| e.to_string())
                                            }) {
            Ok(dataset) => register_dataset(dataset),
            Err(e) => log::warn!("Skipping {}: {}", path.display(), e),
        }
    }
}
