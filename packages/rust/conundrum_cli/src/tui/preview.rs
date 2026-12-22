//! The preview pane: the open file compiled to Conundrum's `Terminal` target, re-compiled when
//! the file changes on disk (when the editor saves).

use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::SystemTime,
};

use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum_with},
        state::parse_state::ConundrumCompileTarget,
    },
    output::text::{
        ansi::{self, AnsiColor},
        terminal_graphics::{KittyImage, TerminalGraphics, TerminalSegment, parse_kitty_images, png_size},
    },
};
use ratatui::{
    buffer::Buffer,
    layout::{Rect, Size},
    widgets::Widget,
};
use ratatui_image::{Image, Resize, picker::Picker, protocol::Protocol};

use super::term_view::draw_screen;

/// The most rows the preview lays out; longer notes are cut off.
const MAX_ROWS: usize = 20_000;

/// Images in the preview: the terminal's protocol (from `ratatui-image`, which also handles
/// Sixel and iTerm2) and the settings math is rendered with.
pub struct ImageSupport {
    pub picker: Picker,
    pub settings: TerminalGraphics,
}

/// An image laid out in the preview: where it starts in the laid-out text, and its size in cells.
struct PlacedImage {
    row: u16,
    col: u16,
    rows: u16,
    cols: u16,
    protocol: Protocol,
}

pub struct Preview {
    file: Option<PathBuf>,
    modified: Option<SystemTime>,
    /// The compiled text (ANSI), or an error message styled the same way.
    text: Option<String>,
    /// The width the text was last compiled for, so tables can wrap to the pane.
    compiled_width: u16,
    /// `text` laid out at `width` columns.
    screen: Option<vt100::Parser>,
    content_rows: u16,
    width: u16,
    viewport_rows: u16,
    scroll: u16,
    images: Option<ImageSupport>,
    placed: Vec<PlacedImage>,
    /// Each compile gets a number, so a slow compile can't overwrite a newer one.
    generation: u64,
    compiling: bool,
    /// Formulas the last compile couldn't draw, with the reason (shown in the pane's title).
    math_failures: Vec<String>,
    sender: Sender<(u64, String, Vec<String>)>,
    results: Receiver<(u64, String, Vec<String>)>,
}

impl Preview {
    pub fn new(images: Option<ImageSupport>) -> Self {
        let (sender, results) = mpsc::channel();
        Preview { file: None,
                  modified: None,
                  text: None,
                  screen: None,
                  content_rows: 0,
                  compiled_width: 0,
                  width: 0,
                  viewport_rows: 0,
                  scroll: 0,
                  images,
                  placed: Vec::new(),
                  generation: 0,
                  compiling: false,
                  math_failures: Vec::new(),
                  sender,
                  results }
    }

    pub fn open(&mut self, file: &Path) {
        self.file = Some(file.to_path_buf());
        self.modified = None;
        self.scroll = 0;
        self.check_for_changes();
    }

    pub fn is_compiling(&self) -> bool {
        self.compiling
    }

    /// Compiles again if the file changed since the last compile.
    pub fn check_for_changes(&mut self) {
        let Some(file) = &self.file else { return };
        let modified = std::fs::metadata(file).and_then(|m| m.modified()).ok();
        if modified.is_some() && modified == self.modified {
            return;
        }
        self.modified = modified;
        self.compile();
    }

    fn compile(&mut self) {
        let Some(file) = self.file.clone() else { return };
        self.generation += 1;
        self.compiling = true;
        let generation = self.generation;
        let sender = self.sender.clone();
        let graphics = self.images.as_ref().map(|i| i.settings.clone());
        let width = (self.compiled_width > 0).then_some(self.compiled_width as usize);
        thread::spawn(move || {
            let text = match std::fs::read_to_string(&file) {
                Ok(content) => {
                    crate::note_datasets::register_datasets_near(&file);
                    crate::module_providers::use_modules_near(&file);
                    let opts = ParseConundrumOptions { content,
                                                       target: ConundrumCompileTarget::Terminal,
                                                       trusted: true,
                                                       ..Default::default() }.for_path(&file);
                    match run_conundrum_with(opts, |state| {
                              state.terminal_graphics = graphics;
                              state.terminal_width = width;
                          }) {
                        Ok(res) => res.content,
                        Err(e) => ansi::fg(AnsiColor::Red, &format!("Conundrum couldn't compile this note:\n\n{:?}", e)),
                    }
                }
                Err(e) => ansi::fg(AnsiColor::Red, &format!("Couldn't read {}: {}", file.display(), e)),
            };
            // Formulas RaTeX couldn't draw; the global list is cleared for the next compile.
            let failures = conundrum_lang::output::text::terminal_graphics::take_failures();
            let _ = sender.send((generation, text, failures));
        });
    }

    /// Why some math is shown as text after the last compile, if any formula couldn't be drawn.
    pub fn math_failure_note(&self) -> Option<String> {
        let first = self.math_failures.first()?;
        Some(match self.math_failures.len() {
            1 => format!("1 formula as text: {}", first),
            n => format!("{} formulas as text, first: {}", n, first),
        })
    }

    /// Takes in finished compiles. Returns true when the preview changed.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;
        while let Ok((generation, text, failures)) = self.results.try_recv() {
            if generation == self.generation {
                self.text = Some(text);
                self.math_failures = failures;
                self.compiling = false;
                self.screen = None;
                changed = true;
            }
        }
        changed
    }

    /// Lays the text out at `width` columns, letting `vt100` wrap long lines. Images are cut out
    /// of the text and placed where the cursor was when they appeared; the text keeps the blank
    /// space reserved for them.
    fn layout(&mut self, width: u16) {
        self.width = width;
        self.placed.clear();
        let Some(text) = &self.text else {
            self.screen = None;
            return;
        };
        let cols = width.max(1) as usize;
        // Rows needed after wrapping, with headroom for wide characters the estimate counts as one.
        let estimate: usize = text.lines().map(|l| ansi::visible_width(l).div_ceil(cols).max(1)).sum();
        let rows = (estimate + estimate / 10 + 8).min(MAX_ROWS) as u16;
        let mut parser = vt100::Parser::new(rows, width.max(1), 0);
        let mut placed = Vec::new();
        for segment in parse_kitty_images(text) {
            match segment {
                TerminalSegment::Text(t) => parser.process(t.replace('\n', "\r\n").as_bytes()),
                TerminalSegment::Image(image) => {
                    let (row, col) = parser.screen().cursor_position();
                    if let Some(p) = self.place(&image, row, col) {
                        placed.push(p);
                    }
                }
            }
        }
        self.content_rows = parser.screen().cursor_position().0 + 1;
        self.screen = Some(parser);
        self.placed = placed;
        self.scroll = self.scroll.min(self.max_scroll());
    }

    /// Prepares `image` for drawing at (`row`, `col`), sized like the space reserved for it.
    fn place(&self, image: &KittyImage, row: u16, col: u16) -> Option<PlacedImage> {
        let support = self.images.as_ref()?;
        let font = support.picker.font_size();
        let (w, h) = png_size(&image.png)?;
        let rows = image.rows.unwrap_or_else(|| (h as f32 / font.height.max(1) as f32).ceil() as u16).max(1);
        let cols = image.cols
                        .unwrap_or_else(|| (w as f32 / font.width.max(1) as f32).ceil() as u16)
                        .max(1);
        let decoded = image::load_from_memory(&image.png).ok()?;
        let protocol = support.picker
                              .new_protocol(decoded, Size::new(cols, rows), Resize::Fit(None))
                              .ok()?;
        Some(PlacedImage { row,
                           col,
                           rows,
                           cols,
                           protocol })
    }

    fn max_scroll(&self) -> u16 {
        self.content_rows.saturating_sub(self.viewport_rows)
    }

    pub fn scroll_by(&mut self, rows: i32) {
        let next = (self.scroll as i32 + rows).clamp(0, self.max_scroll() as i32);
        self.scroll = next as u16;
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll = 0;
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll = self.max_scroll();
    }

    pub fn page_rows(&self) -> i32 {
        (self.viewport_rows / 2).max(1) as i32
    }

    /// How far through the note the view is, as a percentage.
    pub fn scroll_percent(&self) -> u16 {
        match self.max_scroll() {
            0 => 100,
            max => (self.scroll as u32 * 100 / max as u32) as u16,
        }
    }

    pub fn has_content(&self) -> bool {
        self.text.is_some()
    }

    pub fn draw(&mut self, area: Rect, buf: &mut Buffer) {
        self.viewport_rows = area.height;
        // Tables are laid out at compile time, so a new width needs a new compile.
        if area.width != self.compiled_width && self.file.is_some() {
            self.compiled_width = area.width;
            self.compile();
        }
        if self.screen.is_none() || self.width != area.width {
            self.layout(area.width);
        }
        if let Some(parser) = &self.screen {
            draw_screen(parser.screen(), self.scroll, area, buf);
        }
        // Images whose top is in view; the bottom is clipped at the pane's edge.
        let bottom = self.scroll.saturating_add(area.height);
        for image in &self.placed {
            if image.row < self.scroll || image.row >= bottom || image.col >= area.width {
                continue;
            }
            let rect = Rect { x: area.x + image.col,
                              y: area.y + (image.row - self.scroll),
                              width: image.cols.min(area.width - image.col),
                              height: image.rows.min(bottom - image.row) };
            Image::new(&image.protocol).allow_clipping(true).render(rect, buf);
        }
    }
}
