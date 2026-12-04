//! `cdrm print`: a note rendered for the terminal, with math as images where the terminal
//! supports them.

use std::{io::Write, path::Path};

use anyhow::{Context, Result};
use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum_with},
        state::parse_state::ConundrumCompileTarget,
    },
    output::text::terminal_graphics::kitty_to_iterm2,
};

use crate::terminal_images::{ImageProtocol, cell_px, detect_protocol, graphics};

pub fn print_note(file: &Path, images: bool) -> Result<()> {
    let content = std::fs::read_to_string(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let protocol = if images { detect_protocol() } else { None };
    let settings = protocol.map(|_| graphics(cell_px()));
    let opts = ParseConundrumOptions { content,
                                       target: ConundrumCompileTarget::Terminal,
                                       trusted: true,
                                       ..Default::default() };
    // Tables wrap to the terminal; piped output keeps them at full width.
    let width = terminal_size::terminal_size().map(|(w, _)| w.0 as usize);
    let result = run_conundrum_with(opts, |state| {
                     state.terminal_graphics = settings;
                     state.terminal_width = width;
                 })
        .map_err(|e| anyhow::anyhow!("Conundrum couldn't compile {}: {:?}", file.display(), e))?;
    let output = match protocol {
        Some(ImageProtocol::Iterm2) => kitty_to_iterm2(&result.content),
        _ => result.content,
    };
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(output.as_bytes())?;
    stdout.flush()?;
    Ok(())
}
