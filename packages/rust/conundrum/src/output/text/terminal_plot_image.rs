//! Plots drawn as PNG images for terminals that can show them (kitty graphics protocol): 2D line
//! and scatter plots, and pie charts. Drawn with plotters on a tiny-skia canvas, with
//! anti-aliased lines and the Fira Code font, on a transparent background.
//!
//! Needs the `terminal_graphics` feature. Without it, or in a terminal without image support,
//! plots are drawn with Braille characters or as text (see `plot_terminal`).

use std::{
    error::Error,
    fmt,
    sync::Once,
};

use plotters::{
    coord::Shift,
    prelude::*,
    style::{FontStyle, register_font},
};
use plotters_backend::{BackendColor, BackendCoord, BackendStyle, DrawingErrorKind};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

/// Labels are drawn in Fira Code, which ships with Conundrum's web assets.
const FONT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/web_assets/other/fonts/Fira_Code_Regular.ttf"));

pub type Rgb = (u8, u8, u8);

/// The size and colors of a plot image.
pub struct PlotImageStyle {
    pub width: u32,
    pub height: u32,
    /// The size of label text, in pixels.
    pub font_px: f64,
    /// Text and axis color.
    pub foreground: Rgb,
    /// One color per series or slice, repeating.
    pub colors: Vec<Rgb>,
}

impl PlotImageStyle {
    fn color(&self, i: usize) -> RGBColor {
        let (r, g, b) = self.colors.get(i % self.colors.len().max(1)).copied().unwrap_or((128, 128, 128));
        RGBColor(r, g, b)
    }

    fn fg(&self, alpha: f64) -> RGBAColor {
        let (r, g, b) = self.foreground;
        RGBColor(r, g, b).mix(alpha)
    }

    fn scale(&self) -> f64 {
        (self.font_px / 14.0).max(1.0)
    }
}

static FONT_ONCE: Once = Once::new();

fn register_fonts() {
    // Plotters picks fonts by family and style, so every combination it might ask for is the
    // same font.
    FONT_ONCE.call_once(|| {
                 for family in ["sans-serif", "serif", "monospace"] {
                     for style in [FontStyle::Normal, FontStyle::Bold, FontStyle::Italic, FontStyle::Oblique] {
                         if register_font(family, style, FONT).is_err() {
                             log::warn!("Couldn't load the plot font for the terminal.");
                             return;
                         }
                     }
                 }
             });
}

#[derive(Debug)]
pub struct CanvasError;

impl fmt::Display for CanvasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "canvas error")
    }
}

impl Error for CanvasError {}

/// A plotters backend that draws on a tiny-skia pixmap.
struct SkiaBackend<'a> {
    pixmap: &'a mut Pixmap,
}

fn paint(color: BackendColor) -> Paint<'static> {
    let mut paint = Paint::default();
    let (r, g, b) = color.rgb;
    paint.set_color_rgba8(r, g, b, (color.alpha.clamp(0.0, 1.0) * 255.0).round() as u8);
    paint.anti_alias = true;
    paint
}

fn polyline(points: &[BackendCoord], close: bool) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    let (first, rest) = points.split_first()?;
    pb.move_to(first.0 as f32, first.1 as f32);
    for p in rest {
        pb.line_to(p.0 as f32, p.1 as f32);
    }
    if close {
        pb.close();
    }
    pb.finish()
}

impl SkiaBackend<'_> {
    fn stroke(&mut self, points: &[BackendCoord], color: BackendColor, width: u32) {
        if let Some(path) = polyline(points, false) {
            let stroke = Stroke { width: width.max(1) as f32,
                                  line_join: tiny_skia::LineJoin::Round,
                                  line_cap: tiny_skia::LineCap::Round,
                                  ..Stroke::default() };
            self.pixmap.stroke_path(&path, &paint(color), &stroke, Transform::identity(), None);
        }
    }
}

impl DrawingBackend for SkiaBackend<'_> {
    type ErrorType = CanvasError;

    fn get_size(&self) -> (u32, u32) {
        (self.pixmap.width(), self.pixmap.height())
    }

    fn ensure_prepared(&mut self) -> Result<(), DrawingErrorKind<CanvasError>> {
        Ok(())
    }

    fn present(&mut self) -> Result<(), DrawingErrorKind<CanvasError>> {
        Ok(())
    }

    fn draw_pixel(&mut self, point: BackendCoord, color: BackendColor) -> Result<(), DrawingErrorKind<CanvasError>> {
        if let Some(rect) = Rect::from_xywh(point.0 as f32, point.1 as f32, 1.0, 1.0) {
            let mut p = paint(color);
            p.anti_alias = false;
            self.pixmap.fill_rect(rect, &p, Transform::identity(), None);
        }
        Ok(())
    }

    fn draw_line<S: BackendStyle>(&mut self,
                                  from: BackendCoord,
                                  to: BackendCoord,
                                  style: &S)
                                  -> Result<(), DrawingErrorKind<CanvasError>> {
        self.stroke(&[from, to], style.color(), style.stroke_width());
        Ok(())
    }

    fn draw_rect<S: BackendStyle>(&mut self,
                                  upper_left: BackendCoord,
                                  bottom_right: BackendCoord,
                                  style: &S,
                                  fill: bool)
                                  -> Result<(), DrawingErrorKind<CanvasError>> {
        let (x0, y0, x1, y1) = (upper_left.0, upper_left.1, bottom_right.0, bottom_right.1);
        if fill {
            if let Some(rect) = Rect::from_ltrb(x0 as f32, y0 as f32, x1 as f32, y1 as f32) {
                self.pixmap.fill_rect(rect, &paint(style.color()), Transform::identity(), None);
            }
        } else {
            self.stroke(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)], style.color(), style.stroke_width());
        }
        Ok(())
    }

    fn draw_path<S: BackendStyle, I: IntoIterator<Item = BackendCoord>>(&mut self,
                                                                         path: I,
                                                                         style: &S)
                                                                         -> Result<(), DrawingErrorKind<CanvasError>> {
        let points: Vec<BackendCoord> = path.into_iter().collect();
        self.stroke(&points, style.color(), style.stroke_width());
        Ok(())
    }

    fn draw_circle<S: BackendStyle>(&mut self,
                                    center: BackendCoord,
                                    radius: u32,
                                    style: &S,
                                    fill: bool)
                                    -> Result<(), DrawingErrorKind<CanvasError>> {
        if let Some(path) = PathBuilder::from_circle(center.0 as f32, center.1 as f32, radius.max(1) as f32) {
            if fill {
                self.pixmap.fill_path(&path, &paint(style.color()), FillRule::Winding, Transform::identity(), None);
            } else {
                let stroke = Stroke { width: style.stroke_width().max(1) as f32,
                                      ..Stroke::default() };
                self.pixmap.stroke_path(&path, &paint(style.color()), &stroke, Transform::identity(), None);
            }
        }
        Ok(())
    }

    fn fill_polygon<S: BackendStyle, I: IntoIterator<Item = BackendCoord>>(&mut self,
                                                                            vert: I,
                                                                            style: &S)
                                                                            -> Result<(), DrawingErrorKind<CanvasError>> {
        let points: Vec<BackendCoord> = vert.into_iter().collect();
        if let Some(path) = polyline(&points, true) {
            self.pixmap.fill_path(&path, &paint(style.color()), FillRule::Winding, Transform::identity(), None);
        }
        Ok(())
    }
}

/// Draws on a transparent canvas and returns it as a PNG.
fn draw_png(width: u32,
            height: u32,
            draw: impl FnOnce(&DrawingArea<SkiaBackend<'_>, Shift>) -> Result<(), Box<dyn Error>>)
            -> Option<Vec<u8>> {
    let mut pixmap = Pixmap::new(width.max(16), height.max(16))?;
    {
        let root = SkiaBackend { pixmap: &mut pixmap }.into_drawing_area();
        if let Err(e) = draw(&root) {
            log::warn!("Couldn't draw a plot for the terminal: {}", e);
            return None;
        }
        root.present().ok()?;
    }
    pixmap.encode_png().ok()
}

/// One line or set of points: its legend label and its points.
pub struct ImageSeries {
    pub label: Option<String>,
    pub points: Vec<(f64, f64)>,
}

/// A line or scatter plot over the given ranges. Undefined points break the line.
pub fn xy_plot_png(series: &[ImageSeries],
                   x: (f64, f64),
                   y: (f64, f64),
                   x_label: Option<&str>,
                   y_label: Option<&str>,
                   markers: bool,
                   style: &PlotImageStyle)
                   -> Option<Vec<u8>> {
    // Fonts are looked up when a style is made, so they're registered first.
    register_fonts();
    let s = style.scale();
    let font = ("sans-serif", style.font_px).into_font().color(&style.fg(0.85));
    draw_png(style.width, style.height, |root| {
        let mut chart = ChartBuilder::on(root).margin((10.0 * s) as u32)
                                              .margin_right((style.font_px * 2.0) as u32)
                                              .x_label_area_size((style.font_px * if x_label.is_some() { 3.2 } else { 1.8 }) as u32)
                                              .y_label_area_size((style.font_px * if y_label.is_some() { 5.5 } else { 4.0 }) as u32)
                                              .build_cartesian_2d(x.0..x.1, y.0..y.1)?;
        let mut mesh = chart.configure_mesh();
        mesh.light_line_style(style.fg(0.06))
            .bold_line_style(style.fg(0.14))
            .axis_style(style.fg(0.45))
            .label_style(font.clone())
            .x_labels(6)
            .y_labels(5);
        if let Some(l) = x_label {
            mesh.x_desc(l);
        }
        if let Some(l) = y_label {
            mesh.y_desc(l);
        }
        mesh.draw()?;

        let in_range = |p: &(f64, f64)| p.0.is_finite() && p.1.is_finite();
        let mut labeled = false;
        for (i, series) in series.iter().enumerate() {
            let color = style.color(i);
            let width = (2.0 * s).round() as u32;
            let mut first = true;
            if markers {
                let points: Vec<(f64, f64)> = series.points.iter().copied().filter(in_range).collect();
                let drawn = chart.draw_series(points.into_iter().map(|p| Circle::new(p, (3.0 * s) as u32, color.filled())))?;
                if let Some(label) = &series.label {
                    labeled = true;
                    drawn.label(label.clone()).legend(move |(x, y)| Circle::new((x + 8, y), 4, color.filled()));
                }
                continue;
            }
            // Undefined points split the line into segments.
            for segment in series.points.split(|p| !in_range(p)).filter(|seg| !seg.is_empty()) {
                let drawn = chart.draw_series(LineSeries::new(segment.iter().copied(), Color::stroke_width(&color, width)))?;
                if first {
                    if let Some(label) = &series.label {
                        labeled = true;
                        drawn.label(label.clone())
                             .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 16, y)], Color::stroke_width(&color, width)));
                    }
                    first = false;
                }
            }
        }
        if labeled && series.len() > 1 {
            chart.configure_series_labels()
                 .label_font(font.clone())
                 .background_style(TRANSPARENT)
                 .border_style(TRANSPARENT)
                 .position(SeriesLabelPosition::UpperRight)
                 .draw()?;
        }
        Ok(())
    })
}

/// A pie chart, with a percentage on each slice and its label beside it. A `hole` (0–0.9) makes it
/// a donut.
pub fn pie_png(labels: &[String], values: &[f64], hole: f64, style: &PlotImageStyle) -> Option<Vec<u8>> {
    register_fonts();
    let sizes: Vec<f64> = values.iter().map(|v| if v.is_finite() && *v > 0.0 { *v } else { 0.0 }).collect();
    if sizes.iter().sum::<f64>() <= 0.0 {
        return None;
    }
    let colors: Vec<RGBColor> = (0..sizes.len()).map(|i| style.color(i)).collect();
    let font = ("sans-serif", style.font_px).into_font().color(&style.fg(0.85));
    draw_png(style.width, style.height, |root| {
        let (w, h) = root.dim_in_pixel();
        let center = ((w / 2) as i32, (h / 2) as i32);
        let radius = (w.min(h) as f64 / 2.0) - style.font_px * 2.5;
        let mut pie = Pie::new(&center, &radius, &sizes, &colors, labels);
        pie.label_style(font.clone());
        // Light chart colors go with light text (a dark terminal), so the percentages are dark.
        let (r, g, b) = style.foreground;
        let on_slice = if (r as u32 + g as u32 + b as u32) > 384 { RGBColor(24, 24, 28) } else { WHITE };
        pie.percentages(("sans-serif", style.font_px * 0.85).into_font().color(&on_slice));
        if hole > 0.0 {
            pie.donut_hole(radius * hole.clamp(0.0, 0.9));
        }
        root.draw(&pie)?;
        Ok(())
    })
}
