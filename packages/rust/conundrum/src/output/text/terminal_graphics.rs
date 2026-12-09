//! Math as images in the terminal, with the [kitty graphics protocol] (Ghostty, kitty, WezTerm,
//! Konsole).
//!
//! Each image is written as a kitty "transmit and display" escape that leaves the cursor where
//! it was (`C=1`), followed by spaces reserving the cells the image covers, so text after it
//! lines up in any terminal that shows the image. Tools that draw differently read these
//! escapes back with [`parse_kitty_images`]: the TUI places them itself, and `cdrm print`
//! rewrites them for iTerm2.
//!
//! Rendering needs the `terminal_graphics` feature (RaTeX). Without it, or when a formula doesn't
//! render, math stays as LaTeX text.
//!
//! [kitty graphics protocol]: https://sw.kovidgoyal.net/kitty/graphics-protocol/

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::lang::runtime::traits::conundrum_input::ArcState;

/// Math is rendered at this many pixels per em for each pixel of cell height, so it sits at
/// about the size of the terminal's text.
#[cfg_attr(not(feature = "terminal_graphics"), allow(dead_code))]
const EM_PER_CELL_HEIGHT: f32 = 0.85;
/// Block (display) math is drawn this much larger than inline math. Only its size changes: the
/// rows it reserves are counted from the drawn image, so the text after it still lines up.
#[cfg_attr(not(feature = "terminal_graphics"), allow(dead_code))]
const BLOCK_MATH_SCALE: f32 = 1.2;
/// Base64 bytes per escape; the protocol's limit is 4096.
const CHUNK: usize = 4096;

/// How the terminal draws images.
#[derive(Debug, Clone)]
pub struct TerminalGraphics {
    /// The size of one cell in pixels, when the terminal reports it. With it, images are shown at
    /// their native size; without it, they're scaled to a number of rows.
    pub cell_px: Option<(u16, u16)>,
    /// The math color, as RGB. Backgrounds are transparent.
    pub foreground: (u8, u8, u8),
}

impl Default for TerminalGraphics {
    fn default() -> Self {
        TerminalGraphics { cell_px: None,
                           foreground: (0xe6, 0xe6, 0xe6) }
    }
}

/// Whether this build can draw math and plots as images. Without the `terminal_graphics` feature,
/// math is always shown as LaTeX, so tools should say so rather than fail quietly.
pub const AVAILABLE: bool = cfg!(feature = "terminal_graphics");

/// Formulas that couldn't be drawn since the last [`take_failures`], with RaTeX's reason. Logged
/// too, but a full-screen program (`cdrm tui`) hides stderr, so tools read them from here.
static FAILURES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Takes the formulas that couldn't be drawn since the last call.
pub fn take_failures() -> Vec<String> {
    FAILURES.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default()
}

#[cfg_attr(not(feature = "terminal_graphics"), allow(dead_code))]
fn record_failure(message: String) {
    log::warn!("{}", message);
    if let Ok(mut failures) = FAILURES.lock() {
        // Enough to explain; a note full of one unsupported command shouldn't grow this forever.
        if failures.len() < 20 {
            failures.push(message);
        }
    }
}

/// The state's graphics settings, if the terminal can show images.
pub fn graphics(res: &ArcState) -> Option<TerminalGraphics> {
    res.read_arc().terminal_graphics.clone()
}

/// Display math as an image, or `None` to fall back to text.
pub fn block_math(res: &ArcState, latex: &str) -> Option<String> {
    #[cfg(feature = "terminal_graphics")]
    {
        let g = graphics(res)?;
        let cell_h = g.cell_px.map(|c| c.1 as f32).unwrap_or(40.0);
        let png = render_png(&format!("\\displaystyle {}", latex),
                             cell_h * EM_PER_CELL_HEIGHT * BLOCK_MATH_SCALE,
                             g.foreground)?;
        let Some((_, h)) = png_size(&png) else {
            record_failure(format!("RaTeX returned something that isn't a PNG for `{}`", latex));
            return None;
        };
        let rows = ((h as f32 / cell_h).ceil() as u16).max(1);
        // Native size when the cell size is known; otherwise scale to the rows reserved.
        let scale_rows = if g.cell_px.is_some() { None } else { Some(rows) };
        let reserved = std::iter::repeat_n(" ", rows as usize).collect::<Vec<&str>>().join("\n");
        Some(format!("{}{}", kitty_escape(&png, scale_rows, None), reserved))
    }
    #[cfg(not(feature = "terminal_graphics"))]
    {
        let _ = (graphics(res), latex);
        None
    }
}

/// A PNG shown on its own lines, `rows` tall (scaled to fit when the cell size is unknown).
pub fn block_image(png: &[u8], rows: u16, native_size: bool) -> String {
    let scale_rows = if native_size { None } else { Some(rows) };
    let reserved = std::iter::repeat_n(" ", rows as usize).collect::<Vec<&str>>().join("\n");
    format!("{}{}", kitty_escape(png, scale_rows, None), reserved)
}

/// Inline math as a one-row image, or `None` to fall back to text: when the cell size is unknown,
/// or the formula is too tall to read at one row (fractions, sums with limits).
pub fn inline_math(res: &ArcState, latex: &str) -> Option<String> {
    #[cfg(feature = "terminal_graphics")]
    {
        let g = graphics(res)?;
        let (cell_w, cell_h) = g.cell_px?;
        let (cell_w, cell_h) = (cell_w as f32, cell_h as f32);
        let png = render_png(&format!("\\textstyle {}", latex), cell_h * EM_PER_CELL_HEIGHT, g.foreground)?;
        let (w, h) = png_size(&png)?;
        if h as f32 > cell_h * 1.5 {
            return None;
        }
        // Scaled to one row, keeping its proportions.
        let cols = ((w as f32 * (cell_h / h as f32) / cell_w).ceil() as u16).max(1);
        Some(format!("{}{}", kitty_escape(&png, Some(1), Some(cols)), " ".repeat(cols as usize)))
    }
    #[cfg(not(feature = "terminal_graphics"))]
    {
        let _ = (graphics(res), latex);
        None
    }
}

#[cfg(feature = "terminal_graphics")]
fn render_png(latex: &str, font_size: f32, (r, g, b): (u8, u8, u8)) -> Option<Vec<u8>> {
    use ratex_layout::{LayoutOptions, layout, to_display_list};
    use ratex_render::{RenderOptions, render_to_png};

    let colored = format!("{{\\color{{#{:02x}{:02x}{:02x}}}{}}}", r, g, b, latex);
    let nodes = ratex_parser::parse(&colored).map_err(|e| record_failure(format!("Couldn't parse `{}`: {:?}", latex, e)))
                                             .ok()?;
    let list = to_display_list(&layout(&nodes, &LayoutOptions::default()));
    let mut background = ratex_types::color::Color::WHITE;
    background.a = 0.0;
    let options = RenderOptions { font_size,
                                  padding: (font_size * 0.08).round(),
                                  background_color: background,
                                  ..RenderOptions::default() };
    render_to_png(&list, &options).map_err(|e| record_failure(format!("Couldn't draw `{}`: {:?}", latex, e)))
                                  .ok()
}

/// A PNG's width and height, from its header.
pub fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[1..4] != b"PNG" {
        return None;
    }
    let w = u32::from_be_bytes(png[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(png[20..24].try_into().ok()?);
    Some((w, h))
}

/// The escapes that transmit `png` and show it at the cursor without moving it, scaled to
/// `rows` × `cols` cells when given (one alone keeps the proportions).
pub fn kitty_escape(png: &[u8], rows: Option<u16>, cols: Option<u16>) -> String {
    let data = STANDARD.encode(png);
    let mut keys = String::from("a=T,f=100,q=2,C=1");
    if let Some(r) = rows {
        keys += &format!(",r={}", r);
    }
    if let Some(c) = cols {
        keys += &format!(",c={}", c);
    }
    // Base64 is ASCII, so byte chunks are valid strings.
    let chunks: Vec<&str> = data.as_bytes()
                                .chunks(CHUNK)
                                .map(|c| std::str::from_utf8(c).unwrap_or_default())
                                .collect();
    let mut out = String::with_capacity(data.len() + chunks.len() * 16 + keys.len());
    for (i, chunk) in chunks.iter().enumerate() {
        let more = if i + 1 < chunks.len() { 1 } else { 0 };
        if i == 0 {
            out += &format!("\x1b_G{},m={};{}\x1b\\", keys, more, chunk);
        } else {
            out += &format!("\x1b_Gm={};{}\x1b\\", more, chunk);
        }
    }
    out
}

/// One image found in compiled text by [`parse_kitty_images`].
#[derive(Debug, Clone, PartialEq)]
pub struct KittyImage {
    /// The image data (PNG).
    pub png: Vec<u8>,
    /// The `r` and `c` keys, if set.
    pub rows: Option<u16>,
    pub cols: Option<u16>,
}

/// A piece of compiled terminal text: plain text (with styles), or an image.
#[derive(Debug, Clone, PartialEq)]
pub enum TerminalSegment {
    Text(String),
    Image(KittyImage),
}

/// Splits compiled terminal text into text and the kitty images written by this module, joining
/// chunked transmissions back together.
pub fn parse_kitty_images(text: &str) -> Vec<TerminalSegment> {
    let mut segments = Vec::new();
    let mut rest = text;
    let mut current: Option<(KittyImage, String)> = None;
    while let Some(start) = rest.find("\x1b_G") {
        let Some(len) = rest[start..].find("\x1b\\") else { break };
        let before = &rest[..start];
        if !before.is_empty() {
            segments.push(TerminalSegment::Text(before.to_string()));
        }
        let body = &rest[start + 3..start + len];
        rest = &rest[start + len + 2..];

        let (keys, data) = body.split_once(';').unwrap_or((body, ""));
        let mut more = false;
        let mut rows = None;
        let mut cols = None;
        let mut starts_image = false;
        for pair in keys.split(',') {
            match pair.split_once('=') {
                Some(("m", v)) => more = v == "1",
                Some(("r", v)) => rows = v.parse().ok(),
                Some(("c", v)) => cols = v.parse().ok(),
                Some(("a", _)) | Some(("f", _)) => starts_image = true,
                _ => {}
            }
        }
        if starts_image || current.is_none() {
            current = Some((KittyImage { png: Vec::new(),
                                         rows,
                                         cols },
                            String::new()));
        }
        if let Some((_, b64)) = &mut current {
            b64.push_str(data);
        }
        if !more {
            if let Some((mut image, b64)) = current.take() {
                if let Ok(png) = STANDARD.decode(b64) {
                    image.png = png;
                    segments.push(TerminalSegment::Image(image));
                }
            }
        }
    }
    if !rest.is_empty() {
        segments.push(TerminalSegment::Text(rest.to_string()));
    }
    segments
}

/// Rewrites the kitty images in compiled text for iTerm2's inline image protocol (also WezTerm).
/// iTerm2 moves the cursor past an image itself, so the space reserved after each one is dropped.
pub fn kitty_to_iterm2(text: &str) -> String {
    let mut out = String::new();
    let mut skip_reserved: Option<(u16, Option<u16>)> = None;
    for segment in parse_kitty_images(text) {
        match segment {
            TerminalSegment::Image(image) => {
                let mut args = String::from("inline=1;preserveAspectRatio=1");
                if let Some(r) = image.rows {
                    args += &format!(";height={}", r);
                }
                if let Some(c) = image.cols {
                    args += &format!(";width={}", c);
                }
                out += &format!("\x1b]1337;File={}:{}\x07", args, STANDARD.encode(&image.png));
                skip_reserved = Some((image.rows.unwrap_or(1), image.cols));
            }
            TerminalSegment::Text(t) => {
                let t = match skip_reserved.take() {
                    // Inline: the reserved spaces.
                    Some((1, Some(cols))) => t.strip_prefix(&" ".repeat(cols as usize)).unwrap_or(&t).to_string(),
                    // Block: the reserved rows, one space each; iTerm2 leaves the cursor on the
                    // line below the image.
                    Some((_, None)) | Some((_, Some(_))) => {
                        let mut s = t.as_str();
                        while let Some(next) = s.strip_prefix(" \n").or_else(|| s.strip_prefix(' ')) {
                            s = next;
                        }
                        s.to_string()
                    }
                    None => t,
                };
                out += &t;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_png(len: usize) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x10\0\0\0\x08".to_vec();
        png.resize(len, 7);
        png
    }

    /// Catches a missing font source: without fonts every formula silently falls back to text.
    #[cfg(feature = "terminal_graphics")]
    #[test]
    fn renders_math() {
        let png = render_png(r"\frac{a}{b} = \sqrt{c}", 34.0, (255, 255, 255)).expect("RaTeX renders with its fonts");
        assert!(png_size(&png).is_some());
    }

    #[test]
    fn reads_png_size() {
        assert_eq!(png_size(&fake_png(40)), Some((16, 8)));
    }

    #[test]
    fn round_trips_chunked_images() {
        let png = fake_png(10_000);
        let text = format!("before{}after", kitty_escape(&png, Some(3), None));
        assert!(text.matches("\x1b_G").count() > 1, "Large images are chunked");
        let segments = parse_kitty_images(&text);
        assert_eq!(segments,
                   vec![TerminalSegment::Text("before".into()),
                        TerminalSegment::Image(KittyImage { png,
                                                            rows: Some(3),
                                                            cols: None }),
                        TerminalSegment::Text("after".into())]);
    }

    #[test]
    fn converts_to_iterm2() {
        let png = fake_png(40);
        let text = format!("a {}{} b", kitty_escape(&png, Some(1), Some(2)), "  ");
        let out = kitty_to_iterm2(&text);
        assert!(out.starts_with("a \x1b]1337;File=inline=1"));
        assert!(out.ends_with("\x07 b"));
    }
}
