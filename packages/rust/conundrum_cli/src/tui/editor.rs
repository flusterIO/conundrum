//! The editor pane: a terminal editor (Helix by default) in a pseudo-terminal, with its output
//! parsed by `vt100` so the app can draw it.

use std::{
    io::{Read, Write},
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use anyhow::{Context, Result, anyhow};
use portable_pty::{Child, ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};

/// The editor command: `$CDRM_EDITOR` (split on whitespace), or `hx`.
pub fn editor_command() -> Vec<String> {
    std::env::var("CDRM_EDITOR").ok()
                                .map(|s| s.split_whitespace().map(String::from).collect::<Vec<String>>())
                                .filter(|parts| !parts.is_empty())
                                .unwrap_or_else(|| vec![String::from("hx")])
}

pub struct EditorPane {
    parser: vt100::Parser,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    output: Receiver<Vec<u8>>,
    closed: bool,
}

impl EditorPane {
    /// Starts `command file` in `cwd`, on a `rows` × `cols` terminal.
    pub fn spawn(command: &[String], file: &Path, cwd: &Path, rows: u16, cols: u16) -> Result<Self> {
        let (program, args) = command.split_first().ok_or_else(|| anyhow!("No editor command"))?;
        let pair = native_pty_system().openpty(pty_size(rows, cols))?;
        let mut cmd = CommandBuilder::new(program);
        cmd.args(args);
        cmd.arg(file);
        cmd.cwd(cwd);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        let child = pair.slave.spawn_command(cmd).with_context(|| format!("Couldn't start `{}`", program))?;
        // The child holds its own handle to the slave side; keeping ours would stop the reader
        // from seeing the end of output when the editor quits.
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        let (sender, output) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if sender.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        Ok(EditorPane { parser: vt100::Parser::new(rows, cols, 0),
                        master: pair.master,
                        writer,
                        child,
                        output,
                        closed: false })
    }

    pub fn screen(&self) -> &vt100::Screen {
        self.parser.screen()
    }

    pub fn size(&self) -> (u16, u16) {
        self.parser.screen().size()
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        if self.size() == (rows, cols) || rows == 0 || cols == 0 {
            return;
        }
        self.parser.set_size(rows, cols);
        let _ = self.master.resize(pty_size(rows, cols));
    }

    pub fn send(&mut self, bytes: &[u8]) {
        let _ = self.writer.write_all(bytes);
        let _ = self.writer.flush();
    }

    /// Takes in the editor's pending output. Returns true when the screen changed.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;
        loop {
            match self.output.try_recv() {
                Ok(chunk) => {
                    self.parser.process(&chunk);
                    self.answer_queries(&chunk);
                    changed = true;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.closed = true;
                    break;
                }
            }
        }
        changed
    }

    /// True once the editor has quit.
    pub fn has_exited(&mut self) -> bool {
        self.closed || matches!(self.child.try_wait(), Ok(Some(_)))
    }

    /// Answers the terminal queries editors send at startup, which `vt100` doesn't. Without a
    /// reply, crossterm-based editors (Helix) wait for a timeout before drawing.
    fn answer_queries(&mut self, chunk: &[u8]) {
        let contains = |needle: &[u8]| chunk.windows(needle.len()).any(|w| w == needle);
        // Primary device attributes: a VT220-class terminal with ANSI color.
        if contains(b"\x1b[c") || contains(b"\x1b[0c") {
            self.send(b"\x1b[?62;22c");
        }
        // Cursor position.
        if contains(b"\x1b[6n") {
            let (row, col) = self.parser.screen().cursor_position();
            self.send(format!("\x1b[{};{}R", row + 1, col + 1).as_bytes());
        }
        // Background color: report a dark background.
        if contains(b"\x1b]11;?") {
            self.send(b"\x1b]11;rgb:0000/0000/0000\x1b\\");
        }
    }
}

impl Drop for EditorPane {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

fn pty_size(rows: u16, cols: u16) -> PtySize {
    PtySize { rows: rows.max(1),
              cols: cols.max(1),
              pixel_width: 0,
              pixel_height: 0 }
}
