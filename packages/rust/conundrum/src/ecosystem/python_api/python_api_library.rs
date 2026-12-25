//! Notes, tables, images and errors.

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

/// Why a request was refused.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PythonErrorCode {
    BadRequest,
    WrongKey,
    NotFound,
    NoteLimit,
    TooLarge,
    Failed,
}

/// The reply to any request that didn't work.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonError {
    pub code: PythonErrorCode,
    /// Shown to the user as it is.
    pub message: String,
}

/// The reply to `status`, which checks the connection.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonStatus {
    /// Goes up when an older package can no longer talk to the app.
    pub api_version: u32,
    pub app_version: String,
}

/// The reply when there's nothing to say but that it worked.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonDone {
    pub count: u32,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonNote {
    pub id: String,
    pub title: String,
    /// Conundrum source, exactly as it's written.
    pub text: String,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    #[typeshare(serialized_as = "I54")]
    pub created: i64,
    #[typeshare(serialized_as = "I54")]
    pub modified: i64,
}

/// `notes/create`. The reply is a `PythonNote`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonCreateNote {
    pub text: String,
}

/// `notes/get`. The reply is a `PythonNote`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonGetNote {
    /// The note's id or its exact title.
    pub note: String,
}

/// `notes/update`. The reply is a `PythonNote`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonUpdateNote {
    pub id: String,
    pub text: String,
}

/// `notes/preview`, which saves nothing. The reply is a `PythonPage`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonPreviewNote {
    pub text: String,
    pub dark: bool,
}

/// `templates/render`, which saves nothing. The reply is a `PythonText`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonRenderTemplate {
    /// Handlebars.
    pub template: String,
    /// What to fill it in with: a JSON object, as text.
    pub data: String,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonText {
    pub text: String,
}

/// A whole web page.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonPage {
    pub html: String,
}

/// `tables/save`. Replaces the table with this name, if there is one. The reply is a `PythonTable`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonSaveTable {
    pub name: String,
    /// Comma-separated, with a header row.
    pub csv: String,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonTable {
    /// What notes use it by, such as `trial-4`.
    pub name: String,
    pub rows: u32,
    pub columns: Vec<String>,
}

/// `images/save`. Replaces the image with this name, if there is one. The reply is a `PythonImage`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonSaveImage {
    pub name: String,
    /// A file extension, such as `png`.
    pub format: String,
    /// The file, in base64.
    pub data: String,
    pub alt_text: Option<String>,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonImage {
    pub id: String,
    /// What notes use it by.
    pub name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// `arrays/save`. Replaces the array with this name, if there is one. The reply is a `PythonArrayInfo`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonSaveArray {
    pub name: String,
    /// A NumPy .npy file, in base64.
    pub data: String,
}

/// `arrays/get`. The reply is a `PythonArray`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonGetArray {
    pub name: String,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonArrayInfo {
    /// What notes use it by.
    pub name: String,
    /// NumPy's name for the type of its values, such as `float64`.
    pub dtype: String,
    pub shape: Vec<u32>,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonArray {
    pub name: String,
    /// A NumPy .npy file, in base64.
    pub data: String,
}
