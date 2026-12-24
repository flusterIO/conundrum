//! The plot themes, for a host to list in a menu, and a chosen pair of them as the colors
//! `<cdrm-network>` reads.

use strum::IntoEnumIterator;

use crate::lang::lib::ui::components::academic::plotting::themeing::{
    plot_theme::PlotTheme, plot_theme_props::PlotThemeProps,
};

/// Themes of one kind, in the order to list them.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct PlotThemeGroup {
    pub title: String,
    pub themes: Vec<PlotThemeChoice>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct PlotThemeChoice {
    /// What to write in `theme="…"`: `red-blue`.
    pub name: String,
    /// What to show: `Red Blue`.
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum_macros::EnumIter)]
enum Kind {
    App,
    Editor,
    Palette,
    ColorMap,
    Template,
}

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Kind::App => "App",
            Kind::Editor => "Editor",
            Kind::Palette => "Palettes",
            Kind::ColorMap => "Color maps",
            Kind::Template => "Templates",
        }
    }

    /// Names every theme, so a new one has to be put in a group.
    fn of(theme: PlotTheme) -> Kind {
        use PlotTheme::*;
        match theme {
            Conundrum | Zinc | Slate | Stone | Gray | Neutral | Red | Rose | Orange | Yellow | Green | Blue | Violet => Kind::App,
            Dracula | Nord | Gruvbox => Kind::Editor,
            Category10 | Tableau10 | Set1 | Set2 | Set3 | Pastel1 | Pastel2 | Dark2 | Paired | Accent => Kind::Palette,
            Viridis | Inferno | Magma | Plasma | Cividis | Turbo | Warm | Cool | Cubehelix | Rainbow | Sinebow | Spectral
            | RedBlue | RedYellowBlue | Blues | Greens | Greys | Oranges | Purples | Reds => Kind::ColorMap,
            Monochrome | Analogous | Complementary | SplitComplementary | Triad | Tetrad => Kind::Template,
        }
    }
}

fn label(theme: PlotTheme) -> String {
    if theme == PlotTheme::Conundrum {
        return "App colors".to_string();
    }
    let capitalized = |word: &str| {
        let mut letters = word.chars();
        letters.next().map(|first| first.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default()
    };
    theme.to_string().split('-').map(capitalized).collect::<Vec<_>>().join(" ")
}

/// Every plot theme, by kind.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn plot_theme_groups() -> Vec<PlotThemeGroup> {
    Kind::iter().map(|kind| PlotThemeGroup { title: kind.title().to_string(),
                                             themes: PlotTheme::iter().filter(|theme| Kind::of(*theme) == kind)
                                                                      .map(|theme| PlotThemeChoice { name: theme.to_string(),
                                                                                                     label: label(theme) })
                                                                      .collect() })
                .collect()
}

/// The `theme` attribute of `<cdrm-network>` for a light and a dark theme, each a theme's name or a
/// color, as in `<Network lightTheme="…" darkTheme="…" />`. One that can't be read gives its mode
/// the app's chart colors.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn network_theme_json(light: String, dark: String) -> String {
    PlotThemeProps::from_modes(light, dark).colorways_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors(json: &str, mode: &str) -> Vec<String> {
        let json: serde_json::Value = serde_json::from_str(json).expect("is JSON");
        serde_json::from_value(json[mode].clone()).expect("has the mode's colors")
    }

    #[test]
    fn every_theme_is_listed_once_by_a_name_that_works() {
        let names: Vec<String> = plot_theme_groups().into_iter().flat_map(|g| g.themes).map(|t| t.name).collect();
        assert_eq!(names.len(), PlotTheme::iter().count());
        for theme in PlotTheme::iter() {
            assert_eq!(names.iter().filter(|n| n.parse::<PlotTheme>() == Ok(theme)).count(), 1, "{}", theme);
        }
    }

    #[test]
    fn labels_are_words() {
        let groups = plot_theme_groups();
        assert_eq!(groups[0].themes[0], PlotThemeChoice { name: "conundrum".into(), label: "App colors".into() });
        let labels: Vec<String> = groups.into_iter().flat_map(|g| g.themes).map(|t| t.label).collect();
        for label in ["Dracula", "Red Yellow Blue", "Split Complementary"] {
            assert!(labels.iter().any(|l| l == label), "{}: {:?}", label, labels);
        }
    }

    #[test]
    fn each_mode_has_its_own_theme() {
        let json = network_theme_json("dracula".into(), "nord".into());
        assert_eq!(colors(&json, "light")[0], "#bd93f9");
        assert_eq!(colors(&json, "dark")[0], "#88c0d0");
    }

    #[test]
    fn a_color_builds_a_palette_from_it() {
        let json = network_theme_json("#ff0000".into(), "#f00".into());
        let light = colors(&json, "light");
        assert!(light.len() > 1 && light[0].starts_with("#f"), "{:?}", light);
        assert_eq!(light, colors(&json, "dark"));
    }

    #[test]
    fn an_unknown_theme_only_loses_its_own_mode() {
        let json = network_theme_json("nope".into(), "nord".into());
        assert_eq!(colors(&json, "light")[0], "var(--chart-1)");
        assert_eq!(colors(&json, "dark")[0], "#88c0d0");
    }
}
