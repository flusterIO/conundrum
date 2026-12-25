use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use strum_macros::EnumIter;
use typeshare::typeshare;

#[typeshare]
#[derive(strum_macros::Display, Clone, EnumIter, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum InContentDocumentationSource {
    #[serde(rename = "component")]
    #[strum(to_string = "component")]
    ComponentDocs,
    #[serde(rename = "internal-docs")]
    #[strum(to_string = "internal-docs")]
    InternalDocs,
}

/// The code representation of the `?` or `??` flag. When you apply a `?` it
/// sets the documentation to `.Short`, and `.Full` when you apply 2 `??`.
#[typeshare]
#[derive(strum_macros::Display, Clone, EnumIter, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum InContentDocumentationFormat {
    #[serde(rename = "full")]
    #[strum(to_string = "full")]
    Full,
    #[serde(rename = "short")]
    #[strum(to_string = "short")]
    Short,
}

/// These are all of the keys that are available for documentation, apart from
/// component specific documentation.
///
/// The `Components??` flag described here will print a list of documented
/// components, which you can look into for further docs.
#[typeshare]
#[derive(strum_macros::Display, Clone, Copy, EnumIter, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum InContentDocumentationId {
    #[serde(rename = "Markdown")]
    #[strum(to_string = "Markdown")]
    Markdown,
    #[serde(rename = "Docs")]
    #[strum(to_string = "Docs")]
    Docs,
    #[serde(rename = "Syntax")]
    #[strum(to_string = "Syntax")]
    Syntax,
    #[serde(rename = "Jsx")]
    #[strum(to_string = "Jsx")]
    Jsx,
    #[serde(rename = "Code")]
    #[strum(to_string = "Code")]
    Code,
    #[serde(rename = "Sizable")]
    #[strum(to_string = "Sizable")]
    SizableObject,
    #[serde(rename = "Emphasis")]
    #[strum(to_string = "Emphasis")]
    Emphasis,
    #[serde(rename = "Emoji")]
    #[strum(to_string = "Emoji")]
    Emoji,
    /// A searchable list of the icons components accept as an `icon` property. Written in
    /// `conundrum_docgen/templates/docs/embedded/in_content/icon-docs.cdrm`.
    #[serde(rename = "Icon")]
    #[strum(to_string = "Icon")]
    Icon,
    #[serde(rename = "Components")]
    #[strum(to_string = "Components")]
    Components,
    #[serde(rename = "AI")]
    #[strum(to_string = "AI")]
    AI,
    #[serde(rename = "Conundrum")]
    #[strum(to_string = "Conundrum")]
    Conundrum,
    #[serde(rename = "Mermaid")]
    #[strum(to_string = "Mermaid")]
    Mermaid,
    /// Inline and display math, numbering, and symbolic math from `Logic` blocks. Written in
    /// `conundrum_docgen/templates/docs/embedded/in_content/math.cdrm`.
    #[serde(rename = "Math")]
    #[strum(to_string = "Math")]
    Math,
    /// Arrays saved from Python or a `.npy` file, in plots and `Logic` blocks. Written in
    /// `conundrum_docgen/templates/docs/embedded/in_content/n-dimensional-array.cdrm`.
    #[serde(rename = "NDimensionalArray")]
    #[strum(to_string = "NDimensionalArray")]
    NDimensionalArray,
    /// Recording audio into a note in the Fluster apps: marked moments, playback and transcripts.
    /// Written in `conundrum_docgen/templates/docs/embedded/in_content/audio.cdrm`.
    #[serde(rename = "AudioIntegration")]
    #[strum(to_string = "AudioIntegration")]
    AudioIntegration,
}

impl InContentDocumentationId {
    /// One line on what this documentation covers. It's the description in the `Docs??` list,
    /// which `conundrum_docgen` generates from this enum, so new documentation is listed there
    /// automatically.
    pub fn description(self) -> &'static str {
        match self {
            InContentDocumentationId::Markdown => "A quick markdown reference for those just getting started.",
            InContentDocumentationId::Docs => {
                "The one you probably want to remember. This will take you back here."
            }
            InContentDocumentationId::Syntax => "A reference to Conundrum specific syntax.",
            InContentDocumentationId::Jsx => {
                "A quick jsx reference for those that are ready to take advantage of the 'x' in mdx."
            }
            InContentDocumentationId::Code => "Writing code that runs in your notes, in Rhai, and showing code in code blocks.",
            InContentDocumentationId::SizableObject => {
                "The core styling model, especially for container components."
            }
            InContentDocumentationId::Emphasis => {
                "A list of boolean properties that can apply unique styles like `info` or `important`."
            }
            InContentDocumentationId::Emoji => "A sample table of many of the emojis available in Conundrum.",
            InContentDocumentationId::Icon => {
                "Search every icon you can use as the `icon` property of components like `Admonition`."
            }
            InContentDocumentationId::Components => "A list of all available components.",
            InContentDocumentationId::AI => "Fluster's on-device AI components, like note summaries.",
            InContentDocumentationId::Conundrum => {
                "A few details about the Conundrum transpiler that drives Fluster. If you ever want to take your notes elsewhere, this free & open-source tool can convert everything back to regular markdown, plain text, and more!"
            }
            InContentDocumentationId::Mermaid => "Diagrams and flowcharts written as text with Mermaid.",
            InContentDocumentationId::Math => {
                "Inline and display math, equation numbering, and symbolic math from `Logic` blocks."
            }
            InContentDocumentationId::NDimensionalArray => {
                "Bring NumPy arrays into your notes: save them from Python, plot them, and calculate with them."
            }
            InContentDocumentationId::AudioIntegration => {
                "Recording audio into your notes: marking moments, playback and transcripts."
            }
        }
    }

    /// For a property model shared by many components, a few of the components that use it.
    /// `Docs??` lists property models in their own table, and everything else in the main one.
    pub fn property_model_used_in(self) -> Option<&'static [&'static str]> {
        match self {
            InContentDocumentationId::SizableObject => Some(&["Card", "Container", "Admonition"]),
            InContentDocumentationId::Emphasis => Some(&["Highlight", "Underline", "Admonition"]),
            _ => None,
        }
    }

    pub fn to_embedded_file_name(self, format: &InContentDocumentationFormat) -> String {
        let base_file_name = match self {
            InContentDocumentationId::Markdown => "markdown-docs",
            InContentDocumentationId::Docs => "documentation-docs",
            InContentDocumentationId::SizableObject => "sizable-object-docs",
            InContentDocumentationId::Emphasis => "emphasis-docs",
            InContentDocumentationId::Syntax => "syntax-docs",
            InContentDocumentationId::Jsx => "jsx-intro-docs",
            InContentDocumentationId::Emoji => "emoji-docs",
            InContentDocumentationId::Icon => "icon-docs",
            InContentDocumentationId::Components => "generated-component-list",
            InContentDocumentationId::AI => "ai-docs",
            InContentDocumentationId::Conundrum => "conundrum",
            InContentDocumentationId::Code => "code-docs",
            InContentDocumentationId::Mermaid => "mermaid",
            InContentDocumentationId::Math => "math",
            InContentDocumentationId::NDimensionalArray => "n-dimensional-array",
            InContentDocumentationId::AudioIntegration => "audio",
        };
        format!("{}-{}.mdx", base_file_name, format)
    }
}

/// Returns a list of file names, not the complete file path and completely
/// ignores directories.
pub fn get_file_names_in_dir(dir_path: &PathBuf) -> std::io::Result<Vec<String>> {
    let mut file_names = Vec::new();

    // Read the directory entries, handling potential IO errors
    for entry in std::fs::read_dir(dir_path)? {
        let entry = entry?; // Propagate the individual entry's IO error

        let path = entry.path();

        // Check if the entry is a file and not a directory
        if path.is_file() {
            // Extract the file name as an OsStr
            if let Some(file_name_os) = path.file_name() {
                // Convert OsStr to a String, handling potential non-UTF-8 names
                if let Some(file_name_str) = file_name_os.to_str() {
                    file_names.push(file_name_str.to_owned());
                }
            }
        }
    }

    Ok(file_names)
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator;

    use crate::testing::get_workspace_root::get_workspace_root;

    use super::*;

    #[test]
    fn all_in_content_documentation_exists() {
        let root = get_workspace_root();
        let p = std::path::Path::new(&root).join("packages")
                                           .join("rust")
                                           .join("conundrum")
                                           .join("src")
                                           .join("embedded")
                                           .join("in_content_docs");
        let file_names =
            get_file_names_in_dir(&p).expect("Reads 'in_content' notes directory without throwing an error.");
        for doc_format in InContentDocumentationFormat::iter() {
            for id in InContentDocumentationId::iter() {
                let file_name_should_exist = id.to_embedded_file_name(&doc_format.clone());
                assert!(file_names.iter().any(|x| x == &file_name_should_exist),
                        "The {} does not appear to exist.",
                        file_name_should_exist)
            }
        }

        // assert_eq!(result, 4);
    }
}
