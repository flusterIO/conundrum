use crate::lang::runtime::{state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ArcState};

/// Output for a terminal (the `Terminal` compile target): Markdown-like text with ANSI styling,
/// meant to be printed as is. Elements without a terminal-specific look use their Markdown.
pub trait TerminalComponentResult {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String>;
}
