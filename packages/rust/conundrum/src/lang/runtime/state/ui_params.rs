use fake::Dummy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::parsers::markdown::code_block::supported_themes::SupportedCodeBlockTheme;

#[typeshare]
#[derive(Serialize, Deserialize, Debug, Clone, JsonSchema, specta::Type, Dummy)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct UIParams {
    pub dark_mode: bool,
    /// A number 0-n, where n > 1 increases the fontsize.
    pub font_scalar: f32,
    pub math_font_scalar: f32,
    pub syntax_theme: Option<SupportedCodeBlockTheme>,
    /// The base URL of the host's asset library, like Fluster's `fluster-asset://`. When set, an
    /// `Image` whose `src` is a library name or path (no scheme, no leading `/`) loads from
    /// `<base>image/<src>`. See [`UIParams::asset_url`].
    #[serde(default)]
    #[cfg_attr(feature = "uniffi", uniffi(default = None))]
    pub asset_base_url: Option<String>,
}
impl Default for UIParams {
    fn default() -> Self {
        Self { dark_mode: true,
               font_scalar: 1.0,
               math_font_scalar: 1.2,
               syntax_theme: None,
               asset_base_url: None }
    }
}

impl UIParams {
    /// The URL of an asset in the host's library, when the host has one: `kind` is the library
    /// (`image`, `audio`, `model`, `video`, …) and `name` the asset's name or path there.
    pub fn asset_url(&self, kind: &str, name: &str) -> Option<String> {
        let base = self.asset_base_url.as_ref().filter(|b| !b.is_empty())?;
        Some(format!("{}{}/{}", base, kind, encode_asset_path(name.trim())))
    }
}

/// True for an image `src` that names something in the host's library rather than a URL: no
/// scheme (`https:`, `data:`, …) and no leading `/` or `#`. `diagram` and `assets/diagram.png` are
/// library names; `https://…/a.png` and `/Users/me/a.png` aren't.
pub fn is_library_asset_reference(src: &str) -> bool {
    let src = src.trim();
    if src.is_empty() || src.starts_with('/') || src.starts_with('#') {
        return false;
    }
    // A scheme is letters (then letters, digits, `+`, `-`, `.`) before a `:`.
    match src.split_once(':') {
        Some((scheme, _)) => {
            !(scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
              && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
        }
        None => true,
    }
}

/// Percent-encodes everything but unreserved characters and `/`, so a library path stays a path.
fn encode_asset_path(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for byte in name.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => out.push(byte as char),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_references() {
        assert!(is_library_asset_reference("diagram"));
        assert!(is_library_asset_reference("assets/diagrams/triangle.png"));
        assert!(is_library_asset_reference("./triangle.png"));
        assert!(!is_library_asset_reference("https://example.com/a.png"));
        assert!(!is_library_asset_reference("data:image/png;base64,AAAA"));
        assert!(!is_library_asset_reference("/Users/me/a.png"));
        assert!(!is_library_asset_reference(""));
    }

    #[test]
    fn asset_urls() {
        let mut params = UIParams::default();
        assert_eq!(params.asset_url("image", "diagram"), None);
        params.asset_base_url = Some("fluster-asset://".to_string());
        assert_eq!(params.asset_url("image", "my diagram.png").as_deref(), Some("fluster-asset://image/my%20diagram.png"));
        assert_eq!(params.asset_url("image", "a/b.png").as_deref(), Some("fluster-asset://image/a/b.png"));
    }
}
