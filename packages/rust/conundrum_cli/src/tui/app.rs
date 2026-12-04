//! The app: layout, keys, and the event loop.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::Result;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use super::{
    editor::{EditorPane, editor_command},
    finder::{Finder, FinderAction},
    keys::key_to_bytes,
    preview::{ImageSupport, Preview},
};

/// How often the open file is checked for saves.
const CHANGE_CHECK_INTERVAL: Duration = Duration::from_millis(250);

/// Opens the TUI on `path`: a directory, or a file to open straight away (its directory becomes
/// the root). Defaults to the current directory.
pub fn run(path: Option<PathBuf>) -> Result<()> {
    let start = match path {
        Some(p) => p,
        None => std::env::current_dir()?,
    };
    let start = start.canonicalize()?;
    let (root, file) = if start.is_file() {
        (start.parent().map(Path::to_path_buf).unwrap_or_else(|| start.clone()), Some(start))
    } else {
        (start, None)
    };
    let mut terminal = ratatui::init();
    // Ask the terminal what images it can show (after entering the alternate screen, before
    // reading events). Halfblocks would turn formulas into blurs, so math stays text then.
    let (images, math_note) = match ratatui_image::picker::Picker::from_query_stdio() {
        _ if !conundrum_lang::output::text::terminal_graphics::AVAILABLE => {
            (None, Some(String::from("math as text: this cdrm was built without terminal_graphics")))
        }
        Ok(picker) if !matches!(picker.protocol_type(), ratatui_image::picker::ProtocolType::Halfblocks) => {
            let font = picker.font_size();
            let settings = crate::terminal_images::graphics(Some((font.width, font.height)));
            (Some(ImageSupport { picker, settings }), None)
        }
        Ok(_) => (None, Some(String::from("math as text: the terminal can't show images"))),
        Err(e) => (None, Some(format!("math as text: couldn't ask the terminal about images ({:?})", e))),
    };
    let mut app = App::new(root, file, images);
    app.math_note = math_note;
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Editor,
    Preview,
}

struct App {
    root: PathBuf,
    file: Option<PathBuf>,
    editor: Option<EditorPane>,
    /// Why there's no editor, shown in its pane.
    editor_message: Option<String>,
    editor_area: Rect,
    preview: Preview,
    finder: Finder,
    finder_open: bool,
    focus: Focus,
    quit: bool,
    /// The file to open once the layout is known, so the editor starts at its pane's size.
    pending_file: Option<PathBuf>,
    /// Why math shows as text instead of images, if it does. Shown in the preview's header.
    math_note: Option<String>,
}

impl App {
    fn new(root: PathBuf, file: Option<PathBuf>, images: Option<ImageSupport>) -> Self {
        let finder = Finder::new(&root);
        let finder_open = file.is_none();
        App { root,
              file: None,
              editor: None,
              editor_message: None,
              editor_area: Rect::new(0, 0, 80, 24),
              preview: Preview::new(images),
              finder,
              finder_open,
              focus: Focus::Editor,
              quit: false,
              pending_file: file,
              math_note: None }
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        // Lay out once so the editor starts at its pane's size.
        terminal.draw(|f| self.draw(f))?;
        if let Some(file) = self.pending_file.take() {
            self.open(file);
        }
        let mut last_check = Instant::now();
        let mut dirty = true;
        while !self.quit {
            if let Some(editor) = &mut self.editor {
                dirty |= editor.pump();
                if editor.has_exited() {
                    self.editor = None;
                    self.editor_message =
                        Some(String::from("The editor closed.\n\nEnter reopens it, Ctrl-p opens another file."));
                    dirty = true;
                }
            }
            dirty |= self.preview.pump();
            if last_check.elapsed() >= CHANGE_CHECK_INTERVAL {
                self.preview.check_for_changes();
                last_check = Instant::now();
            }
            if dirty {
                terminal.draw(|f| self.draw(f))?;
                dirty = false;
            }
            if event::poll(Duration::from_millis(16))? {
                match event::read()? {
                    Event::Key(key) if key.kind != KeyEventKind::Release => self.on_key(key),
                    _ => {}
                }
                dirty = true;
            }
        }
        Ok(())
    }

    fn open(&mut self, file: PathBuf) {
        self.preview.open(&file);
        self.file = Some(file);
        self.focus = Focus::Editor;
        self.start_editor();
    }

    fn start_editor(&mut self) {
        let Some(file) = &self.file else { return };
        // Stop the old editor first: two editors on one file would fight over saves.
        self.editor = None;
        let command = editor_command();
        match EditorPane::spawn(&command, file, &self.root, self.editor_area.height, self.editor_area.width) {
            Ok(editor) => {
                self.editor = Some(editor);
                self.editor_message = None;
            }
            Err(e) => {
                self.editor_message = Some(format!("{:#}\n\nInstall Helix (`hx`), or set CDRM_EDITOR to the \
                                                    editor to run, e.g. CDRM_EDITOR=nvim.",
                                                   e));
            }
        }
    }

    // MARK: Keys

    fn on_key(&mut self, key: KeyEvent) {
        if self.finder_open {
            match self.finder.input(key) {
                FinderAction::None => {}
                FinderAction::Close => self.finder_open = false,
                FinderAction::Open(file) => {
                    self.finder_open = false;
                    self.open(file);
                }
            }
            return;
        }

        // App keys work in either pane. They're chosen to stay clear of Helix's own bindings.
        if key.modifiers == KeyModifiers::CONTROL {
            match key.code {
                KeyCode::Char('q') => {
                    self.quit = true;
                    return;
                }
                KeyCode::Char('p') => {
                    self.finder.rescan();
                    self.finder_open = true;
                    return;
                }
                KeyCode::Char('t') => {
                    self.focus = match self.focus {
                        Focus::Editor => Focus::Preview,
                        Focus::Preview => Focus::Editor,
                    };
                    return;
                }
                _ => {}
            }
        }

        match self.focus {
            Focus::Editor => match &mut self.editor {
                Some(editor) => {
                    if let Some(bytes) = key_to_bytes(&key, editor.screen().application_cursor()) {
                        editor.send(&bytes);
                    }
                }
                None if key.code == KeyCode::Enter => self.start_editor(),
                None => {}
            },
            Focus::Preview => self.on_preview_key(key),
        }
    }

    fn on_preview_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let page = self.preview.page_rows();
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.preview.scroll_by(1),
            KeyCode::Char('k') | KeyCode::Up => self.preview.scroll_by(-1),
            KeyCode::Char('d') if ctrl => self.preview.scroll_by(page),
            KeyCode::Char('u') if ctrl => self.preview.scroll_by(-page),
            KeyCode::PageDown | KeyCode::Char(' ') => self.preview.scroll_by(page * 2),
            KeyCode::PageUp => self.preview.scroll_by(-page * 2),
            KeyCode::Char('g') | KeyCode::Home => self.preview.scroll_to_top(),
            KeyCode::Char('G') | KeyCode::End => self.preview.scroll_to_bottom(),
            KeyCode::Esc | KeyCode::Char('i') | KeyCode::Enter => self.focus = Focus::Editor,
            _ => {}
        }
    }

    // MARK: Drawing

    fn draw(&mut self, frame: &mut Frame) {
        let [header, body, footer] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
        let [editor_area, preview_area] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(body);
        // A rule between the panes, drawn as the preview's left border.
        let preview_block = Block::default().borders(Borders::LEFT).border_style(Style::default().fg(Color::DarkGray));
        let preview_inner = preview_block.inner(preview_area);
        let preview_text_area = Rect { x: preview_inner.x + 1,
                                       width: preview_inner.width.saturating_sub(2),
                                       ..preview_inner };

        self.draw_header(frame, header, editor_area.width);
        self.draw_editor(frame, editor_area);
        frame.render_widget(preview_block, preview_area);
        if self.preview.has_content() {
            self.preview.draw(preview_text_area, frame.buffer_mut());
        } else if self.file.is_some() {
            frame.render_widget(muted("Compiling…"), preview_text_area);
        }
        self.draw_footer(frame, footer);
        if self.finder_open {
            self.finder.draw(frame, body);
        }
    }

    fn draw_editor(&mut self, frame: &mut Frame, area: Rect) {
        self.editor_area = area;
        match &mut self.editor {
            Some(editor) => {
                editor.resize(area.height, area.width);
                super::term_view::draw_screen(editor.screen(), 0, area, frame.buffer_mut());
                let screen = editor.screen();
                if self.focus == Focus::Editor && !self.finder_open && !screen.hide_cursor() {
                    let (row, col) = screen.cursor_position();
                    frame.set_cursor_position((area.x + col, area.y + row));
                }
            }
            None => {
                let message = self.editor_message.clone().unwrap_or_else(|| {
                                                              String::from("Ctrl-p opens a file.")
                                                          });
                let padded = Rect { x: area.x + 2,
                                    y: area.y + 1,
                                    width: area.width.saturating_sub(4),
                                    height: area.height.saturating_sub(1) };
                frame.render_widget(muted(&message).wrap(Wrap { trim: false }), padded);
            }
        }
    }

    fn draw_header(&self, frame: &mut Frame, area: Rect, editor_width: u16) {
        let [left, right] =
            Layout::horizontal([Constraint::Length(editor_width), Constraint::Min(0)]).areas(area);
        let title = |text: String, focused: bool| {
            let style = if focused {
                Style::default().fg(Color::Black).bg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray).bg(Color::DarkGray)
            };
            Paragraph::new(Line::from(Span::raw(format!(" {}", text)))).style(style)
        };
        let file = self.file
                       .as_ref()
                       .map(|f| f.strip_prefix(&self.root).unwrap_or(f).display().to_string())
                       .unwrap_or_else(|| String::from("no file"));
        let mut preview_state = if self.preview.is_compiling() {
            String::from("preview · compiling…")
        } else if self.preview.has_content() {
            format!("preview · {}%", self.preview.scroll_percent())
        } else {
            String::from("preview")
        };
        if let Some(note) = &self.math_note {
            preview_state += &format!(" · {}", note);
        } else if let Some(note) = self.preview.math_failure_note() {
            preview_state += &format!(" · {}", note);
        }
        frame.render_widget(title(file, self.focus == Focus::Editor), left);
        frame.render_widget(title(preview_state, self.focus == Focus::Preview), right);
    }

    fn draw_footer(&self, frame: &mut Frame, area: Rect) {
        let key = |k: &'static str| Span::styled(k, Style::default().fg(Color::Cyan));
        let label = |l: &'static str| Span::styled(l, Style::default().fg(Color::DarkGray));
        let mut spans = vec![key(" ^p"), label(" open  "), key("^t"), label(" switch pane  "), key("^q"), label(" quit")];
        if self.focus == Focus::Preview {
            spans.extend([label("   ·   "),
                          key("j/k"),
                          label(" scroll  "),
                          key("^d/^u"),
                          label(" half page  "),
                          key("g/G"),
                          label(" top/bottom  "),
                          key("esc"),
                          label(" editor")]);
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
    }
}

fn muted(text: &str) -> Paragraph<'_> {
    Paragraph::new(text).style(Style::default().fg(Color::DarkGray))
}
