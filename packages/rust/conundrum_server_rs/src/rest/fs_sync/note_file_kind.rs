use std::path::Path;

use conundrum_lang::lang::constants::file_types::ParsableFileType;
use serde::{Deserialize, Serialize};

/// Every kind of file the sync API can report.
///
/// To sync a new kind of file, add a variant here, give it a
/// [`SyncFileCategory`] in [`NoteFileKind::category`], and teach
/// [`NoteFileKind::from_path`] its extension. Clients only receive the kinds
/// they request, so older clients are unaffected.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoteFileKind {
    // -- Notes (UTF-8 text, served by `/contents`) --
    #[serde(rename = "cdrm")]
    Cdrm,
    /// A presentation (`.cdrmx`): a note always shown as its slides.
    #[serde(rename = "cdrmx")]
    Cdrmx,
    #[serde(rename = "md")]
    Markdown,
    #[serde(rename = "mdx")]
    Mdx,
    // -- Images (binary, served by `/image_contents`) --
    #[serde(rename = "png")]
    Png,
    /// `.jpg`, `.jpeg` and `.jpe`.
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "gif")]
    Gif,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "svg")]
    Svg,
    #[serde(rename = "avif")]
    Avif,
    #[serde(rename = "heic")]
    Heic,
    #[serde(rename = "heif")]
    Heif,
    /// `.tif` and `.tiff`.
    #[serde(rename = "tiff")]
    Tiff,
    #[serde(rename = "bmp")]
    Bmp,
}

/// How a kind of file is read and which endpoint serves its contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncFileCategory {
    /// UTF-8 text with front matter.
    Note,
    /// Raw bytes, sent base64 encoded.
    Image,
}

impl NoteFileKind {
    pub fn notes() -> Vec<NoteFileKind> {
        vec![NoteFileKind::Cdrm, NoteFileKind::Cdrmx, NoteFileKind::Markdown, NoteFileKind::Mdx]
    }

    pub fn images() -> Vec<NoteFileKind> {
        vec![NoteFileKind::Png,
             NoteFileKind::Jpeg,
             NoteFileKind::Gif,
             NoteFileKind::Webp,
             NoteFileKind::Svg,
             NoteFileKind::Avif,
             NoteFileKind::Heic,
             NoteFileKind::Heif,
             NoteFileKind::Tiff,
             NoteFileKind::Bmp]
    }

    pub fn all() -> Vec<NoteFileKind> {
        let mut kinds = NoteFileKind::notes();
        kinds.extend(NoteFileKind::images());
        kinds
    }

    pub fn category(&self) -> SyncFileCategory {
        match self {
            NoteFileKind::Cdrm | NoteFileKind::Cdrmx | NoteFileKind::Markdown | NoteFileKind::Mdx => SyncFileCategory::Note,
            NoteFileKind::Png
            | NoteFileKind::Jpeg
            | NoteFileKind::Gif
            | NoteFileKind::Webp
            | NoteFileKind::Svg
            | NoteFileKind::Avif
            | NoteFileKind::Heic
            | NoteFileKind::Heif
            | NoteFileKind::Tiff
            | NoteFileKind::Bmp => SyncFileCategory::Image,
        }
    }

    pub fn from_parsable(file_type: ParsableFileType) -> Option<NoteFileKind> {
        match file_type {
            ParsableFileType::Cdrm => Some(NoteFileKind::Cdrm),
            ParsableFileType::Cdrmx => Some(NoteFileKind::Cdrmx),
            ParsableFileType::Markdown => Some(NoteFileKind::Markdown),
            ParsableFileType::Mdx => Some(NoteFileKind::Mdx),
            _ => None,
        }
    }

    fn image_from_extension(extension: &str) -> Option<NoteFileKind> {
        match extension.to_ascii_lowercase().as_str() {
            "png" => Some(NoteFileKind::Png),
            "jpg" | "jpeg" | "jpe" => Some(NoteFileKind::Jpeg),
            "gif" => Some(NoteFileKind::Gif),
            "webp" => Some(NoteFileKind::Webp),
            "svg" => Some(NoteFileKind::Svg),
            "avif" => Some(NoteFileKind::Avif),
            "heic" => Some(NoteFileKind::Heic),
            "heif" => Some(NoteFileKind::Heif),
            "tif" | "tiff" => Some(NoteFileKind::Tiff),
            "bmp" => Some(NoteFileKind::Bmp),
            _ => None,
        }
    }

    /// Resolves the kind from a path's extension. Note kinds reuse Conundrum's
    /// own extension rules so the two never drift apart.
    pub fn from_path(path: &Path) -> Option<NoteFileKind> {
        let extension = path.extension()?.to_str()?;
        if let Some(note) =
            ParsableFileType::try_from(extension.to_string()).ok().and_then(NoteFileKind::from_parsable)
        {
            return Some(note);
        }
        NoteFileKind::image_from_extension(extension)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_note_kinds_from_extensions() {
        assert_eq!(NoteFileKind::from_path(Path::new("a/b.cdrm")), Some(NoteFileKind::Cdrm));
        assert_eq!(NoteFileKind::from_path(Path::new("talk.cdrmx")), Some(NoteFileKind::Cdrmx));
        assert_eq!(NoteFileKind::from_path(Path::new("a/b.MD")), Some(NoteFileKind::Markdown));
        assert_eq!(NoteFileKind::from_path(Path::new("b.mdx")), Some(NoteFileKind::Mdx));
        assert_eq!(NoteFileKind::from_path(Path::new("b.pdf")), None);
        assert_eq!(NoteFileKind::from_path(Path::new("b.txt")), None);
        assert_eq!(NoteFileKind::from_path(Path::new("no_extension")), None);
    }

    #[test]
    fn resolves_image_kinds_and_aliases() {
        assert_eq!(NoteFileKind::from_path(Path::new("a/b.png")), Some(NoteFileKind::Png));
        assert_eq!(NoteFileKind::from_path(Path::new("b.JPG")), Some(NoteFileKind::Jpeg));
        assert_eq!(NoteFileKind::from_path(Path::new("b.jpeg")), Some(NoteFileKind::Jpeg));
        assert_eq!(NoteFileKind::from_path(Path::new("b.tif")), Some(NoteFileKind::Tiff));
        assert_eq!(NoteFileKind::from_path(Path::new("b.heic")), Some(NoteFileKind::Heic));
        assert_eq!(NoteFileKind::Png.category(), SyncFileCategory::Image);
        assert_eq!(NoteFileKind::Cdrm.category(), SyncFileCategory::Note);
    }

    #[test]
    fn notes_and_images_partition_all_kinds() {
        let all = NoteFileKind::all();
        assert!(all.iter().all(|k| NoteFileKind::notes().contains(k) != NoteFileKind::images().contains(k)));
        assert!(NoteFileKind::notes().iter().all(|k| k.category() == SyncFileCategory::Note));
        assert!(NoteFileKind::images().iter().all(|k| k.category() == SyncFileCategory::Image));
    }
}
