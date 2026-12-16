use serde::{Deserialize, Serialize};
use specta::Type;
use strum::EnumIter;

use crate::ecosystem::error_handling::conundrum_fs_error::ConundrumFSError;

/// All string representations must match the file type, without the leading
/// period.
#[derive(Serialize,
           Deserialize,
           strum_macros::Display,
           strum_macros::EnumString,
           Clone,
           PartialEq,
           Eq,
           EnumIter,
           Hash,
           Debug,
           Type)]
pub enum ParsableFileType {
    #[serde(rename = "cdrm")]
    #[strum(to_string = "cdrm")]
    Cdrm,
    /// A presentation: a Conundrum note that is always compiled in presentation mode.
    #[serde(rename = "cdrmx")]
    #[strum(to_string = "cdrmx")]
    Cdrmx,
    #[serde(rename = "md")]
    #[strum(to_string = "md")]
    Markdown,
    #[serde(rename = "mdx")]
    #[strum(to_string = "mdx")]
    Mdx,
    #[serde(rename = "typst")]
    #[strum(to_string = "typst")]
    Typst,
    #[serde(rename = "npy")]
    #[strum(to_string = "npy")]
    Numpy,
    #[serde(rename = "ipynb")]
    #[strum(to_string = "ipynb")]
    Notebook,
    #[serde(rename = "json")]
    #[strum(to_string = "json")]
    Json,
    #[serde(rename = "pdf")]
    #[strum(to_string = "pdf")]
    Pdf,
    #[serde(rename = "html")]
    #[strum(to_string = "html")]
    Html,
}

impl TryFrom<String> for ParsableFileType {
    type Error = ConundrumFSError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "cdrm" => Ok(Self::Cdrm),
            "cdrmx" => Ok(Self::Cdrmx),
            "md" => Ok(Self::Markdown),
            "mdx" => Ok(Self::Mdx),
            "typst" => Ok(Self::Typst),
            "ipynb" => Ok(Self::Notebook),
            "json" => Ok(Self::Json),
            "pdf" => Ok(Self::Pdf),
            "html" => Ok(Self::Html),
            _ => Err(ConundrumFSError::UnsupportedFileExtension(value.clone())),
        }
    }
}

impl ParsableFileType {
    /// True for a `.cdrmx` file: a presentation, compiled with
    /// [`ConundrumModifier::PresentationMode`](crate::lang::runtime::state::parse_state::ConundrumModifier::PresentationMode).
    pub fn is_presentation_path(path: &std::path::Path) -> bool {
        path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("cdrmx"))
    }

    pub fn extension_is_conundrum_file(ext: &str) -> bool {
        [Self::Cdrm.to_string().as_str(), "cdrmx", "mdx", "md"].contains(&ext)
    }

    /// Returns the file type name and glob for the ignore crate.
    pub fn to_ignore_types(&self) -> (&'static str, &'static str) {
        match self {
            Self::Cdrm => ("conundrum", "*.cdrm"),
            Self::Cdrmx => ("cdrmx", "*.cdrmx"),
            Self::Mdx => ("mdx", "*.mdx"),
            Self::Markdown => ("markdown", "*.md"),
            Self::Typst => ("typst", "*.typst"),
            Self::Numpy => ("numpy", "*.npy"),
            Self::Notebook => ("ipynb", "*.ipynb"),
            Self::Json => ("json", "*.json"),
            Self::Pdf => ("pdf", "*.pdf"),
            Self::Html => ("html", "*.html"),
        }
    }
}
