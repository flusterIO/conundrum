use std::str::FromStr;

use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use crate::{
    lang::lib::ui::components::academic::plotting::themeing::{
        color_math::{Harmony, Rgb, even_scale, gradient_scale, hex, parse_hex, sample_gradient},
        plot_theme_trait::{PlotColorMap, PlotThemeTrait, color_stops, conundrum_color_rgb},
    },
    output::html::web_specific_traits::css_value_representable::CSSValueRepresentable,
    parsers::conundrum::color::conundrum_color::ConundrumColor,
};

/// A plot's color theme, set with `theme`, `lightTheme` or `darkTheme`
/// (`theme="viridis"`, `theme="triad" color="#e11d48"`).
///
/// - **App themes** match Conundrum's themes; `conundrum`, the default, uses the app's chart
///   colors and follows light and dark mode.
/// - **Editor themes**: popular palettes such as `dracula`.
/// - **Palettes** (`category10`, `set2`, …) and **color maps** (`viridis`, `magma`, …) from
///   `colorous` (d3's scales).
/// - **Templates** (`monochrome`, `analogous`, `complementary`, `split-complementary`, `triad`,
///   `tetrad`) build a palette from the plot's `color`.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default, strum_macros::Display, strum_macros::EnumIter)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum PlotTheme {
    // App themes, matching Conundrum's theme names.
    #[default]
    Conundrum,
    Zinc,
    Slate,
    Stone,
    Gray,
    Neutral,
    Red,
    Rose,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    // Editor themes.
    Dracula,
    Nord,
    Gruvbox,
    // Palettes.
    Category10,
    Tableau10,
    Set1,
    Set2,
    Set3,
    Pastel1,
    Pastel2,
    Dark2,
    Paired,
    Accent,
    // Color maps.
    Viridis,
    Inferno,
    Magma,
    Plasma,
    Cividis,
    Turbo,
    Warm,
    Cool,
    Cubehelix,
    Rainbow,
    Sinebow,
    Spectral,
    RedBlue,
    RedYellowBlue,
    Blues,
    Greens,
    Greys,
    Oranges,
    Purples,
    Reds,
    // Templates, built from the plot's `color`.
    Monochrome,
    Analogous,
    Complementary,
    SplitComplementary,
    Triad,
    Tetrad,
}

/// Conundrum's brand color, the base for templates when no `color` is given.
const BRAND: Rgb = (11, 165, 233);

impl FromStr for PlotTheme {
    type Err = String;

    /// Theme names ignore case, `-`, `_` and spaces: `RedBlue`, `red-blue` and `red_blue` all work.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let norm = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        let wanted = norm(s);
        if wanted == "fluster" || wanted == "default" {
            return Ok(PlotTheme::Conundrum);
        }
        PlotTheme::iter().find(|t| norm(&t.to_string()) == wanted)
                         .ok_or_else(|| format!("`{}` isn't a plot theme. Try `viridis`, `dracula`, `triad` or a color.", s))
    }
}

fn hexes(colors: &[Rgb]) -> Vec<String> {
    colors.iter().map(|c| hex(*c)).collect()
}

fn from_palette(colors: &[&str]) -> PlotColorMap {
    let colorway: Vec<String> = colors.iter().map(|c| c.to_string()).collect();
    PlotColorMap { colorscale: color_stops(even_scale(&colorway[..colorway.len().min(3)])),
                   colorway }
}

fn from_categorical(colors: &[colorous::Color]) -> PlotColorMap {
    let rgb: Vec<Rgb> = colors.iter().map(|c| (c.r, c.g, c.b)).collect();
    let colorway = hexes(&rgb);
    PlotColorMap { colorscale: color_stops(even_scale(&colorway[..colorway.len().min(3)])),
                   colorway }
}

fn from_gradient(gradient: &colorous::Gradient) -> PlotColorMap {
    PlotColorMap { colorway: hexes(&sample_gradient(gradient, 8)),
                   colorscale: color_stops(gradient_scale(gradient, 11)) }
}

fn from_harmony(harmony: Harmony, base: Rgb) -> PlotColorMap {
    PlotColorMap { colorway: hexes(&harmony.colors(base)),
                   colorscale: color_stops(even_scale(&hexes(&harmony.scale(base)))) }
}

impl PlotTheme {
    /// The template used to build a palette from one color: the theme itself for templates,
    /// monochrome for the gray app themes, analogous otherwise.
    fn harmony(&self) -> Harmony {
        match self {
            PlotTheme::Monochrome | PlotTheme::Zinc | PlotTheme::Slate | PlotTheme::Stone | PlotTheme::Gray | PlotTheme::Neutral => {
                Harmony::Monochrome
            }
            PlotTheme::Complementary => Harmony::Complementary,
            PlotTheme::SplitComplementary => Harmony::SplitComplementary,
            PlotTheme::Triad => Harmony::Triad,
            PlotTheme::Tetrad => Harmony::Tetrad,
            _ => Harmony::Analogous,
        }
    }

    /// The primary color of the app themes, as in their CSS.
    fn app_primary(&self) -> Option<&'static str> {
        Some(match self {
            PlotTheme::Zinc => "#71717a",
            PlotTheme::Slate => "#64748b",
            PlotTheme::Stone => "#78716c",
            PlotTheme::Gray => "#6b7280",
            PlotTheme::Neutral => "#737373",
            PlotTheme::Red => "#ef4444",
            PlotTheme::Rose => "#e11d48",
            PlotTheme::Orange => "#f97316",
            PlotTheme::Yellow => "#eab308",
            PlotTheme::Green => "#22c55e",
            PlotTheme::Blue => "#3b82f6",
            PlotTheme::Violet => "#8b5cf6",
            _ => return None,
        })
    }
}

impl PlotThemeTrait for PlotTheme {
    fn to_colormap(&self) -> PlotColorMap {
        if let Some(primary) = self.app_primary() {
            return from_harmony(self.harmony(), parse_hex(primary).unwrap_or(BRAND));
        }
        match self {
            PlotTheme::Conundrum => {
                let colorway: Vec<String> = (1..=12).map(|n| format!("var(--chart-{})", n)).collect();
                PlotColorMap { colorscale: color_stops(even_scale(&[colorway[0].clone(), colorway[6].clone(), colorway[1].clone()])),
                               colorway }
            }
            PlotTheme::Dracula => from_palette(&["#bd93f9", "#ff79c6", "#8be9fd", "#50fa7b", "#ffb86c", "#ff5555", "#f1fa8c"]),
            PlotTheme::Nord => from_palette(&["#88c0d0", "#81a1c1", "#5e81ac", "#bf616a", "#d08770", "#ebcb8b", "#a3be8c", "#b48ead"]),
            PlotTheme::Gruvbox => from_palette(&["#83a598", "#fb4934", "#b8bb26", "#fabd2f", "#d3869b", "#8ec07c", "#fe8019"]),
            PlotTheme::Category10 => from_categorical(&colorous::CATEGORY10),
            PlotTheme::Tableau10 => from_categorical(&colorous::TABLEAU10),
            PlotTheme::Set1 => from_categorical(&colorous::SET1),
            PlotTheme::Set2 => from_categorical(&colorous::SET2),
            PlotTheme::Set3 => from_categorical(&colorous::SET3),
            PlotTheme::Pastel1 => from_categorical(&colorous::PASTEL1),
            PlotTheme::Pastel2 => from_categorical(&colorous::PASTEL2),
            PlotTheme::Dark2 => from_categorical(&colorous::DARK2),
            PlotTheme::Paired => from_categorical(&colorous::PAIRED),
            PlotTheme::Accent => from_categorical(&colorous::ACCENT),
            PlotTheme::Viridis => from_gradient(&colorous::VIRIDIS),
            PlotTheme::Inferno => from_gradient(&colorous::INFERNO),
            PlotTheme::Magma => from_gradient(&colorous::MAGMA),
            PlotTheme::Plasma => from_gradient(&colorous::PLASMA),
            PlotTheme::Cividis => from_gradient(&colorous::CIVIDIS),
            PlotTheme::Turbo => from_gradient(&colorous::TURBO),
            PlotTheme::Warm => from_gradient(&colorous::WARM),
            PlotTheme::Cool => from_gradient(&colorous::COOL),
            PlotTheme::Cubehelix => from_gradient(&colorous::CUBEHELIX),
            PlotTheme::Rainbow => from_gradient(&colorous::RAINBOW),
            PlotTheme::Sinebow => from_gradient(&colorous::SINEBOW),
            PlotTheme::Spectral => from_gradient(&colorous::SPECTRAL),
            PlotTheme::RedBlue => from_gradient(&colorous::RED_BLUE),
            PlotTheme::RedYellowBlue => from_gradient(&colorous::RED_YELLOW_BLUE),
            PlotTheme::Blues => from_gradient(&colorous::BLUES),
            PlotTheme::Greens => from_gradient(&colorous::GREENS),
            PlotTheme::Greys => from_gradient(&colorous::GREYS),
            PlotTheme::Oranges => from_gradient(&colorous::ORANGES),
            PlotTheme::Purples => from_gradient(&colorous::PURPLES),
            PlotTheme::Reds => from_gradient(&colorous::REDS),
            // Templates without a color use the brand color.
            _ => from_harmony(self.harmony(), BRAND),
        }
    }

    fn from_color(&self, color: ConundrumColor) -> PlotColorMap {
        match conundrum_color_rgb(&color) {
            Some(rgb) => from_harmony(self.harmony(), rgb),
            // A CSS variable or emphasis can't be computed with, so it leads the app's colors.
            None => {
                let mut map = PlotTheme::Conundrum.to_colormap();
                let css = color.as_css_value();
                map.colorway.insert(0, css.clone());
                map.colorscale = color_stops(even_scale(&[css, map.colorway[1].clone()]));
                map
            }
        }
    }

    fn from_colors(&self, colors: Vec<ConundrumColor>) -> PlotColorMap {
        let colorway: Vec<String> = colors.iter().map(|c| c.as_css_value()).collect();
        if colorway.is_empty() {
            return self.to_colormap();
        }
        PlotColorMap { colorscale: color_stops(even_scale(&colorway)),
                       colorway }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_names_ignore_case_and_separators() {
        assert_eq!("RedBlue".parse::<PlotTheme>(), Ok(PlotTheme::RedBlue));
        assert_eq!("red-blue".parse::<PlotTheme>(), Ok(PlotTheme::RedBlue));
        assert_eq!("split_complementary".parse::<PlotTheme>(), Ok(PlotTheme::SplitComplementary));
        assert_eq!("fluster".parse::<PlotTheme>(), Ok(PlotTheme::Conundrum));
        assert!("nope".parse::<PlotTheme>().is_err());
    }

    #[test]
    fn every_theme_has_colors() {
        for theme in PlotTheme::iter() {
            let map = theme.to_colormap();
            assert!(!map.colorway.is_empty(), "{} has series colors", theme);
            assert!(map.colorscale.len() >= 2, "{} has a scale", theme);
        }
    }

    #[test]
    fn the_default_follows_the_app_theme() {
        assert_eq!(PlotTheme::default().to_colormap().colorway[0], "var(--chart-1)");
    }
}
