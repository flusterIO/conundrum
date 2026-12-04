//! Color math for plot themes, on plain sRGB colors: harmonies built from one color (triad,
//! analogous, …), samples of `colorous` color maps, and hex formatting. Kept free of Conundrum
//! types so it's easy to test.

use palette::{FromColor, Okhsl, Srgb};

/// An sRGB color, 0–255 per channel.
pub type Rgb = (u8, u8, u8);

pub fn hex((r, g, b): Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

/// Parses `#rgb` or `#rrggbb`.
pub fn parse_hex(s: &str) -> Option<Rgb> {
    let h = s.trim().strip_prefix('#')?;
    let channel = |i: usize, len: usize| -> Option<u8> {
        let v = u8::from_str_radix(&h[i..i + len], 16).ok()?;
        Some(if len == 1 { v * 17 } else { v })
    };
    match h.len() {
        3 => Some((channel(0, 1)?, channel(1, 1)?, channel(2, 1)?)),
        6 => Some((channel(0, 2)?, channel(2, 2)?, channel(4, 2)?)),
        _ => None,
    }
}

fn to_okhsl((r, g, b): Rgb) -> Okhsl {
    Okhsl::from_color(Srgb::new(r, g, b).into_format::<f32>())
}

fn from_okhsl(c: Okhsl) -> Rgb {
    let s: Srgb<f32> = Srgb::from_color(c);
    let s: Srgb<u8> = s.into_format();
    (s.red, s.green, s.blue)
}

/// `color` with its hue turned by `degrees` and its lightness set to `lightness` (0–1) when given.
/// Hue and lightness are perceptual (Okhsl), so the colors of a harmony look equally bright.
pub fn shift(color: Rgb, degrees: f32, lightness: Option<f32>) -> Rgb {
    let mut c = to_okhsl(color);
    c.hue = (c.hue.into_positive_degrees() + degrees).into();
    if let Some(l) = lightness {
        c.lightness = l.clamp(0.0, 1.0);
    }
    from_okhsl(c)
}

/// The color's lightness (Okhsl, 0–1).
pub fn lightness(color: Rgb) -> f32 {
    to_okhsl(color).lightness
}

/// How a harmony spreads colors around a base color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harmony {
    /// One hue, from dark to light.
    Monochrome,
    /// Neighboring hues, 30° apart.
    Analogous,
    /// The color and its opposite, each in two shades.
    Complementary,
    /// The color and the two hues beside its opposite.
    SplitComplementary,
    /// Three hues, 120° apart, each in two shades.
    Triad,
    /// Four hues, 90° apart, each in two shades.
    Tetrad,
}

impl Harmony {
    /// The harmony's colors for `base`, in the order series use them.
    pub fn colors(&self, base: Rgb) -> Vec<Rgb> {
        let l = lightness(base);
        // A second shade for each hue: lighter for dark colors, darker for light ones.
        let other = if l < 0.6 { (l + 0.2).min(0.9) } else { (l - 0.25).max(0.25) };
        let hues_in_two_shades = |hues: &[f32]| -> Vec<Rgb> {
            let mut out: Vec<Rgb> = hues.iter().map(|h| shift(base, *h, None)).collect();
            out.extend(hues.iter().map(|h| shift(base, *h, Some(other))));
            out
        };
        match self {
            Harmony::Monochrome => [0.3, 0.42, 0.54, 0.66, 0.78, 0.88].iter().map(|l| shift(base, 0.0, Some(*l))).collect(),
            Harmony::Analogous => [0.0, 30.0, -30.0, 60.0, -60.0, 90.0].iter().map(|h| shift(base, *h, None)).collect(),
            Harmony::Complementary => hues_in_two_shades(&[0.0, 180.0]),
            Harmony::SplitComplementary => hues_in_two_shades(&[0.0, 150.0, 210.0]),
            Harmony::Triad => hues_in_two_shades(&[0.0, 120.0, 240.0]),
            Harmony::Tetrad => hues_in_two_shades(&[0.0, 90.0, 180.0, 270.0]),
        }
    }

    /// A continuous scale for surfaces and heat maps: for a monochrome harmony, dark to light;
    /// otherwise from the base color through its partners.
    pub fn scale(&self, base: Rgb) -> Vec<Rgb> {
        match self {
            Harmony::Monochrome => [0.2, 0.45, 0.7, 0.92].iter().map(|l| shift(base, 0.0, Some(*l))).collect(),
            Harmony::Analogous => vec![shift(base, -60.0, None), base, shift(base, 60.0, None)],
            Harmony::Complementary | Harmony::SplitComplementary => {
                vec![base, shift(base, 0.0, Some(0.95)), shift(base, 180.0, None)]
            }
            Harmony::Triad => vec![base, shift(base, 120.0, None), shift(base, 240.0, None)],
            Harmony::Tetrad => vec![base, shift(base, 90.0, None), shift(base, 180.0, None), shift(base, 270.0, None)],
        }
    }
}

/// `n` colors from a continuous `colorous` gradient, skipping its extreme ends (often nearly
/// white or black) so every series stays visible.
pub fn sample_gradient(gradient: &colorous::Gradient, n: usize) -> Vec<Rgb> {
    (0..n).map(|i| {
              let t = 0.1 + 0.8 * (i as f64) / ((n.max(2) - 1) as f64);
              let c = gradient.eval_continuous(t);
              (c.r, c.g, c.b)
          })
          .collect()
}

/// A Plotly color scale (stops from 0 to 1) from a `colorous` gradient.
pub fn gradient_scale(gradient: &colorous::Gradient, stops: usize) -> Vec<(f64, String)> {
    (0..stops).map(|i| {
                  let t = i as f64 / (stops - 1) as f64;
                  let c = gradient.eval_continuous(t);
                  (t, hex((c.r, c.g, c.b)))
              })
              .collect()
}

/// A Plotly color scale with `colors` spread evenly from 0 to 1.
pub fn even_scale(colors: &[String]) -> Vec<(f64, String)> {
    match colors.len() {
        0 => Vec::new(),
        1 => vec![(0.0, colors[0].clone()), (1.0, colors[0].clone())],
        n => colors.iter().enumerate().map(|(i, c)| (i as f64 / (n - 1) as f64, c.clone())).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_hex() {
        assert_eq!(parse_hex("#0ba5e9"), Some((11, 165, 233)));
        assert_eq!(parse_hex("#fff"), Some((255, 255, 255)));
        assert_eq!(hex((11, 165, 233)), "#0ba5e9");
        assert_eq!(parse_hex("blue"), None);
    }

    #[test]
    fn harmonies_keep_the_base_color_first() {
        let base = (225, 29, 72);
        for harmony in [Harmony::Analogous, Harmony::Complementary, Harmony::Triad, Harmony::Tetrad] {
            let colors = harmony.colors(base);
            let first = colors[0];
            let close = |a: u8, b: u8| (a as i32 - b as i32).abs() <= 2;
            assert!(close(first.0, base.0) && close(first.1, base.1) && close(first.2, base.2),
                    "{:?} starts with the base color: {:?}",
                    harmony,
                    first);
            assert!(colors.len() >= 4);
        }
    }

    #[test]
    fn a_triad_spreads_the_hue() {
        let colors = Harmony::Triad.colors((225, 29, 72));
        assert_ne!(colors[0], colors[1]);
        assert_ne!(colors[1], colors[2]);
    }

    #[test]
    fn monochrome_runs_dark_to_light() {
        let colors = Harmony::Monochrome.colors((11, 165, 233));
        assert!(lightness(colors[0]) < lightness(*colors.last().unwrap()));
    }

    #[test]
    fn samples_colorous_maps() {
        assert_eq!(sample_gradient(&colorous::VIRIDIS, 5).len(), 5);
        let scale = gradient_scale(&colorous::VIRIDIS, 11);
        assert_eq!(scale.first().unwrap().0, 0.0);
        assert_eq!(scale.last().unwrap().0, 1.0);
    }
}
