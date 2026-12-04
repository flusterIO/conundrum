//! Which image protocol the terminal speaks, and the settings math images are rendered with.

use std::io::IsTerminal;

use conundrum_lang::output::text::terminal_graphics::TerminalGraphics;

/// Image protocols `cdrm print` can write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    /// The kitty graphics protocol: Ghostty, Rex, kitty, Konsole.
    Kitty,
    /// iTerm2's inline images: iTerm2, WezTerm.
    Iterm2,
}

/// The protocol of the terminal on stdout, from its environment. `None` when stdout isn't a
/// terminal, or inside tmux (which needs passthrough to forward images).
pub fn detect_protocol() -> Option<ImageProtocol> {
    // `CDRM_IMAGES=kitty|iterm2|off` overrides detection, for terminals that support images but
    // don't say so (over ssh, inside other tools).
    match std::env::var("CDRM_IMAGES").unwrap_or_default().to_lowercase().as_str() {
        "kitty" => return Some(ImageProtocol::Kitty),
        "iterm2" | "iterm" => return Some(ImageProtocol::Iterm2),
        "off" | "none" | "0" => return None,
        _ => {}
    }
    if !std::io::stdout().is_terminal() || std::env::var_os("TMUX").is_some() {
        return None;
    }
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let (term, program) = (var("TERM"), var("TERM_PROGRAM"));
    // Rex is built on libghostty, so it speaks the same protocol. Its terminfo (`rex terminfo
    // setup`) sets TERM=xterm-rex.
    if program == "ghostty"
       || term == "xterm-ghostty"
       || term == "xterm-rex"
       || program.eq_ignore_ascii_case("rex")
       || term.contains("kitty")
       || std::env::var_os("KITTY_WINDOW_ID").is_some()
       || std::env::var_os("KONSOLE_VERSION").is_some()
    {
        Some(ImageProtocol::Kitty)
    } else if program == "iTerm.app" || program == "WezTerm" {
        Some(ImageProtocol::Iterm2)
    } else {
        None
    }
}

/// Why [`detect_protocol`] found no image protocol, for telling the user why math is text.
pub fn no_images_reason() -> String {
    if std::env::var("CDRM_IMAGES").is_ok_and(|v| matches!(v.to_lowercase().as_str(), "off" | "none" | "0")) {
        return String::from("CDRM_IMAGES turns images off");
    }
    if !std::io::stdout().is_terminal() {
        return String::from("output isn't a terminal");
    }
    if std::env::var_os("TMUX").is_some() {
        return String::from("running inside tmux, which doesn't pass images through");
    }
    format!("this terminal isn't one that shows images (TERM={}, TERM_PROGRAM={}). Ghostty, Rex, kitty, \
             Konsole, iTerm2 and WezTerm are supported; set CDRM_IMAGES=kitty or CDRM_IMAGES=iterm2 if yours is one of them",
            std::env::var("TERM").unwrap_or_default(),
            std::env::var("TERM_PROGRAM").unwrap_or_default())
}

/// Rendering settings for the given cell size, with the math color from `CDRM_MATH_COLOR`
/// (`#rrggbb`; light gray by default, for dark themes).
pub fn graphics(cell_px: Option<(u16, u16)>) -> TerminalGraphics {
    let mut graphics = TerminalGraphics { cell_px: cell_px.filter(|(w, h)| *w > 0 && *h > 0),
                                          ..Default::default() };
    if let Some(color) = std::env::var("CDRM_MATH_COLOR").ok().and_then(|c| parse_hex_color(&c)) {
        graphics.foreground = color;
    }
    graphics
}

/// The cell size in pixels, from the terminal's reported window size.
pub fn cell_px() -> Option<(u16, u16)> {
    let size = ratatui::crossterm::terminal::window_size().ok()?;
    if size.columns == 0 || size.rows == 0 || size.width == 0 || size.height == 0 {
        return None;
    }
    Some((size.width / size.columns, size.height / size.rows))
}

fn parse_hex_color(s: &str) -> Option<(u8, u8, u8)> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some((channel(0)?, channel(2)?, channel(4)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colors() {
        assert_eq!(parse_hex_color("#1a2B3c"), Some((0x1a, 0x2b, 0x3c)));
        assert_eq!(parse_hex_color("nope"), None);
    }
}
