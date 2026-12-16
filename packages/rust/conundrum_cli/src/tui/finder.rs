//! The file finder: every note under the root (respecting `.gitignore`), filtered by a fuzzy
//! query.

use std::path::{Path, PathBuf};

use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

/// Files the finder lists.
const NOTE_EXTENSIONS: &[&str] = &["cdrm", "cdrmx", "mdx", "md"];

pub enum FinderAction {
    None,
    Close,
    Open(PathBuf),
}

pub struct Finder {
    root: PathBuf,
    /// Paths relative to `root`.
    files: Vec<String>,
    query: String,
    /// Indices into `files`, best match first.
    matches: Vec<usize>,
    selected: usize,
    matcher: SkimMatcherV2,
}

impl Finder {
    pub fn new(root: &Path) -> Self {
        let mut finder = Finder { root: root.to_path_buf(),
                                  files: Vec::new(),
                                  query: String::new(),
                                  matches: Vec::new(),
                                  selected: 0,
                                  matcher: SkimMatcherV2::default() };
        finder.rescan();
        finder
    }

    /// Lists the notes again and clears the query.
    pub fn rescan(&mut self) {
        let mut files: Vec<String> =
            ignore::WalkBuilder::new(&self.root).build()
                                                .filter_map(Result::ok)
                                                .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
                                                .map(|e| e.into_path())
                                                .filter(|p| {
                                                    p.extension()
                                                     .and_then(|e| e.to_str())
                                                     .is_some_and(|e| NOTE_EXTENSIONS.contains(&e))
                                                })
                                                .filter_map(|p| {
                                                    p.strip_prefix(&self.root)
                                                     .ok()
                                                     .map(|r| r.to_string_lossy().into_owned())
                                                })
                                                .collect();
        files.sort();
        self.files = files;
        self.query.clear();
        self.update_matches();
    }

    fn update_matches(&mut self) {
        if self.query.is_empty() {
            self.matches = (0..self.files.len()).collect();
        } else {
            let mut scored: Vec<(i64, usize)> =
                self.files
                    .iter()
                    .enumerate()
                    .filter_map(|(i, f)| self.matcher.fuzzy_match(f, &self.query).map(|score| (score, i)))
                    .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            self.matches = scored.into_iter().map(|(_, i)| i).collect();
        }
        self.selected = 0;
    }

    fn move_selection(&mut self, delta: i32) {
        if self.matches.is_empty() {
            return;
        }
        let len = self.matches.len() as i32;
        self.selected = (self.selected as i32 + delta).rem_euclid(len) as usize;
    }

    pub fn input(&mut self, key: KeyEvent) -> FinderAction {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => return FinderAction::Close,
            KeyCode::Char('c') if ctrl => return FinderAction::Close,
            KeyCode::Enter => {
                return match self.matches.get(self.selected) {
                    Some(&i) => FinderAction::Open(self.root.join(&self.files[i])),
                    None => FinderAction::None,
                };
            }
            KeyCode::Up => self.move_selection(-1),
            KeyCode::Down | KeyCode::Tab => self.move_selection(1),
            KeyCode::BackTab => self.move_selection(-1),
            KeyCode::Char('p' | 'k') if ctrl => self.move_selection(-1),
            KeyCode::Char('n' | 'j') if ctrl => self.move_selection(1),
            KeyCode::Char('u') if ctrl => {
                self.query.clear();
                self.update_matches();
            }
            KeyCode::Backspace => {
                self.query.pop();
                self.update_matches();
            }
            KeyCode::Char(c) if !ctrl => {
                self.query.push(c);
                self.update_matches();
            }
            _ => {}
        }
        FinderAction::None
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let popup = centered(area, 72, 20);
        frame.render_widget(Clear, popup);
        let block = Block::bordered().border_type(BorderType::Rounded)
                                     .border_style(Style::default().fg(Color::DarkGray))
                                     .title(Span::styled(" Open ", Style::default().add_modifier(Modifier::BOLD)))
                                     .title_bottom(Line::from(Span::styled(format!(" {}/{} ",
                                                                                   self.matches.len(),
                                                                                   self.files.len()),
                                                                           Style::default().fg(Color::DarkGray)))
                                                   .right_aligned());
        let inner = block.inner(popup);
        frame.render_widget(block, popup);
        let [input_area, list_area] = Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).areas(inner);

        let input = Line::from(vec![Span::styled("› ", Style::default().fg(Color::Cyan)),
                                    Span::raw(self.query.as_str())]);
        frame.render_widget(Paragraph::new(input), input_area);
        frame.set_cursor_position((input_area.x + 2 + self.query.chars().count() as u16, input_area.y));

        if self.files.is_empty() {
            frame.render_widget(Paragraph::new(Span::styled("No .cdrm, .mdx or .md files here.",
                                                            Style::default().fg(Color::DarkGray))),
                                list_area);
            return;
        }
        let rows = list_area.height as usize;
        let first = self.selected.saturating_sub(rows.saturating_sub(1));
        let lines: Vec<Line> = self.matches
                                   .iter()
                                   .enumerate()
                                   .skip(first)
                                   .take(rows)
                                   .map(|(n, &i)| {
                                       let path = &self.files[i];
                                       if n == self.selected {
                                           Line::from(Span::styled(format!("▌ {}", path),
                                                                   Style::default().fg(Color::Cyan)
                                                                                   .add_modifier(Modifier::BOLD)))
                                       } else {
                                           Line::from(Span::raw(format!("  {}", path)))
                                       }
                                   })
                                   .collect();
        frame.render_widget(Paragraph::new(lines), list_area);
    }
}

/// A `width` × `height` rect centered in `area`, shrunk to fit.
fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width.saturating_sub(4));
    let height = height.min(area.height.saturating_sub(2));
    Rect { x: area.x + (area.width - width) / 2,
           y: area.y + (area.height - height) / 3,
           width,
           height }
}
