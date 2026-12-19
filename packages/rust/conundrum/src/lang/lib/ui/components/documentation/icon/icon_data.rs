use askama::Template;
use lucide_icons::Icon;

use crate::output::html::glue::glue_code_rust::copy_to_clipboard_src::CopyToClipboardSource;

/// One icon in the `Icon??` documentation. Clicking it copies its name.
///
/// ## Template (HTML)
///
/// ```askama
/// <div class="w-full h-full grid grid-cols-1 grid-rows-[1fr_auto] cursor-pointer p-2" onclick="window.conundrum.copyString('{{name}}', '{{CopyToClipboardSource::IconName}}')">
/// <div class="flex flex-col justify-center items-center w-full h-full font-lucide text-4xl">{{glyph}}</div>
/// <div class="w-full max-w-full overflow-y-hidden overflow-x-auto no-scrollbar text-center flex flex-col justify-center items-center text-sm text-fd-card-foreground/80">{{name}}</div>
/// </div>
/// ```
#[derive(Debug, Clone, Template)]
#[template(ext = "html", in_doc = true)]
pub struct IconData {
    pub name: String,
    /// The icon's character in the Lucide font.
    pub glyph: char,
}

impl From<Icon> for IconData {
    fn from(icon: Icon) -> Self {
        IconData { name: icon.to_string(),
                   glyph: icon.unicode() }
    }
}
