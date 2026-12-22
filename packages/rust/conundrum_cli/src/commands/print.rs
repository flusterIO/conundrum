//! `cdrm print`: a note rendered for the terminal, with math as images where the terminal
//! supports them.

use std::{io::Write, path::Path};

use anyhow::{Context, Result};
use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum_with},
        state::parse_state::ConundrumCompileTarget,
    },
    output::text::terminal_graphics::{self, kitty_to_iterm2},
};

use crate::terminal_images::{ImageProtocol, cell_px, detect_protocol, graphics, no_images_reason};

pub fn print_note(file: &Path, images: bool) -> Result<()> {
    let content = std::fs::read_to_string(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    crate::note_datasets::register_datasets_near(file);
    crate::module_providers::use_modules_near(file);
    print_options(terminal_options(content).for_path(file), images)
        .with_context(|| format!("Conundrum couldn't compile {}", file.display()))
}

/// Options for compiling `content` for the terminal.
fn terminal_options(content: String) -> ParseConundrumOptions {
    ParseConundrumOptions { content,
                            target: ConundrumCompileTarget::Terminal,
                            trusted: true,
                            ..Default::default() }
}

/// Renders Conundrum content for the terminal and writes it to standard output, with math as
/// images where the terminal supports them.
pub fn print_conundrum(content: String, images: bool) -> Result<()> {
    print_options(terminal_options(content), images)
}

/// Compiles with `opts` for the terminal and writes the result to standard output, with math as
/// images where the terminal supports them.
fn print_options(opts: ParseConundrumOptions, images: bool) -> Result<()> {
    let protocol = if images && terminal_graphics::AVAILABLE { detect_protocol() } else { None };
    if images && !terminal_graphics::AVAILABLE {
        eprintln!("Showing math as LaTeX: this cdrm was built without the `terminal_graphics` feature. \
                   Reinstall it with its default features (`cargo install conundrum_cli`).");
    } else if images && protocol.is_none() {
        eprintln!("Showing math as LaTeX: {}.", no_images_reason());
    }
    let cells = protocol.and_then(|_| cell_px());
    if protocol.is_some() && cells.is_none() {
        eprintln!("The terminal didn't report its cell size, so inline math is shown as LaTeX.");
    }
    let settings = protocol.map(|_| graphics(cells));
    // Tables wrap to the terminal; piped output keeps them at full width.
    let width = terminal_size::terminal_size().map(|(w, _)| w.0 as usize);
    let result = run_conundrum_with(opts, |state| {
                     state.terminal_graphics = settings;
                     state.terminal_width = width;
                 })
        .map_err(|e| anyhow::anyhow!("{:?}", e))?;
    let output = match protocol {
        Some(ImageProtocol::Iterm2) => kitty_to_iterm2(&result.content),
        _ => result.content,
    };
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(output.as_bytes())?;
    stdout.flush()?;
    let failures = terminal_graphics::take_failures();
    if !failures.is_empty() {
        eprintln!("\n{} formula(s) shown as LaTeX because RaTeX couldn't draw them:", failures.len());
        for failure in failures {
            eprintln!("  {}", failure);
        }
    }
    Ok(())
}
