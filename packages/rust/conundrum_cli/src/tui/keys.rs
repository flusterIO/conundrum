//! Turns key presses into the bytes a terminal would send, for the editor in the left pane.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The xterm modifier parameter (`1` means none), or `None` when no modifier is held.
fn modifier_param(modifiers: KeyModifiers) -> Option<u8> {
    let mut n = 0;
    if modifiers.contains(KeyModifiers::SHIFT) {
        n += 1;
    }
    if modifiers.contains(KeyModifiers::ALT) {
        n += 2;
    }
    if modifiers.contains(KeyModifiers::CONTROL) {
        n += 4;
    }
    if n == 0 { None } else { Some(n + 1) }
}

/// Arrows, Home and End: `ESC [ X`, `ESC O X` in application cursor mode, or `ESC [ 1 ; m X`.
fn cursor_key(letter: char, modifiers: KeyModifiers, application_cursor: bool) -> Vec<u8> {
    match modifier_param(modifiers) {
        Some(m) => format!("\x1b[1;{}{}", m, letter).into_bytes(),
        None if application_cursor => format!("\x1bO{}", letter).into_bytes(),
        None => format!("\x1b[{}", letter).into_bytes(),
    }
}

/// Keys like Delete and Page Up: `ESC [ n ~`, or `ESC [ n ; m ~`.
fn tilde_key(n: u8, modifiers: KeyModifiers) -> Vec<u8> {
    match modifier_param(modifiers) {
        Some(m) => format!("\x1b[{};{}~", n, m).into_bytes(),
        None => format!("\x1b[{}~", n).into_bytes(),
    }
}

fn function_key(n: u8, modifiers: KeyModifiers) -> Option<Vec<u8>> {
    let ss3 = |letter: char| match modifier_param(modifiers) {
        Some(m) => format!("\x1b[1;{}{}", m, letter).into_bytes(),
        None => format!("\x1bO{}", letter).into_bytes(),
    };
    Some(match n {
        1 => ss3('P'),
        2 => ss3('Q'),
        3 => ss3('R'),
        4 => ss3('S'),
        5 => tilde_key(15, modifiers),
        6 => tilde_key(17, modifiers),
        7 => tilde_key(18, modifiers),
        8 => tilde_key(19, modifiers),
        9 => tilde_key(20, modifiers),
        10 => tilde_key(21, modifiers),
        11 => tilde_key(23, modifiers),
        12 => tilde_key(24, modifiers),
        _ => return None,
    })
}

/// The bytes for `key`, or `None` for keys a terminal can't send.
pub fn key_to_bytes(key: &KeyEvent, application_cursor: bool) -> Option<Vec<u8>> {
    let mods = key.modifiers;
    let ctrl = mods.contains(KeyModifiers::CONTROL);
    let alt = mods.contains(KeyModifiers::ALT);
    let bytes = match key.code {
        KeyCode::Char(c) => {
            let mut bytes = if ctrl {
                match c.to_ascii_lowercase() {
                    l @ 'a'..='z' => vec![l as u8 - b'a' + 1],
                    ' ' | '@' | '2' => vec![0],
                    '[' | '3' => vec![0x1b],
                    '\\' | '4' => vec![0x1c],
                    ']' | '5' => vec![0x1d],
                    '^' | '6' => vec![0x1e],
                    '_' | '-' | '7' => vec![0x1f],
                    _ => c.to_string().into_bytes(),
                }
            } else {
                c.to_string().into_bytes()
            };
            if alt {
                bytes.insert(0, 0x1b);
            }
            bytes
        }
        KeyCode::Enter => alt_prefixed(alt, b"\r"),
        KeyCode::Tab => alt_prefixed(alt, b"\t"),
        KeyCode::BackTab => b"\x1b[Z".to_vec(),
        KeyCode::Backspace => alt_prefixed(alt, if ctrl { b"\x08" } else { b"\x7f" }),
        KeyCode::Esc => vec![0x1b],
        KeyCode::Up => cursor_key('A', mods, application_cursor),
        KeyCode::Down => cursor_key('B', mods, application_cursor),
        KeyCode::Right => cursor_key('C', mods, application_cursor),
        KeyCode::Left => cursor_key('D', mods, application_cursor),
        KeyCode::Home => cursor_key('H', mods, application_cursor),
        KeyCode::End => cursor_key('F', mods, application_cursor),
        KeyCode::Insert => tilde_key(2, mods),
        KeyCode::Delete => tilde_key(3, mods),
        KeyCode::PageUp => tilde_key(5, mods),
        KeyCode::PageDown => tilde_key(6, mods),
        KeyCode::F(n) => function_key(n, mods)?,
        _ => return None,
    };
    Some(bytes)
}

fn alt_prefixed(alt: bool, bytes: &[u8]) -> Vec<u8> {
    let mut out = if alt { vec![0x1b] } else { Vec::new() };
    out.extend_from_slice(bytes);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Vec<u8> {
        key_to_bytes(&KeyEvent::new(code, modifiers), false).unwrap()
    }

    #[test]
    fn encodes_common_keys() {
        assert_eq!(key(KeyCode::Char('x'), KeyModifiers::NONE), b"x");
        assert_eq!(key(KeyCode::Char('s'), KeyModifiers::CONTROL), vec![0x13]);
        assert_eq!(key(KeyCode::Char('b'), KeyModifiers::ALT), b"\x1bb");
        assert_eq!(key(KeyCode::Up, KeyModifiers::NONE), b"\x1b[A");
        assert_eq!(key(KeyCode::Right, KeyModifiers::CONTROL), b"\x1b[1;5C");
        assert_eq!(key(KeyCode::PageDown, KeyModifiers::NONE), b"\x1b[6~");
    }
}
