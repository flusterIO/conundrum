use serde::{Deserialize, Serialize};

use crate::{
    lang::lib::ui::components::academic::plotting::themeing::{
        plot_theme::PlotTheme,
        plot_theme_trait::{PlotColorMap, PlotThemeTrait},
    },
    parsers::conundrum::{color::conundrum_color::ConundrumColor, logic::object::object::ConundrumObject},
};

/// A plot's colors in light and dark mode, from its theme properties:
///
/// - `theme`: both modes, a [`PlotTheme`] name or a color (`theme="magma"`, `theme="#e11d48"`).
/// - `lightTheme`, `darkTheme`: one mode, overriding `theme`.
/// - `color`: a base color for the theme's template (`theme="triad" color="#e11d48"`).
/// - `colors`: the exact series colors, in order (`colors={["#e11d48", "#0ea5e9"]}` or
///   `colors="#e11d48, #0ea5e9"`).
///
/// With none of these the plot uses the app's chart colors, which follow its theme and mode.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlotThemeProps {
    pub light: PlotColorMap,
    pub dark: PlotColorMap,
    /// A theme property that couldn't be read. The plot still draws, with the default colors.
    pub error: Option<String>,
}

/// A theme property's value: a theme, or a color to build a palette from.
enum ThemeValue {
    Theme(PlotTheme),
    Color(ConundrumColor),
}

fn read_theme(props: &ConundrumObject, key: &str, error: &mut Option<String>) -> Option<ThemeValue> {
    let value = props.get_string(key, None).ok()?.0;
    if let Ok(theme) = value.parse::<PlotTheme>() {
        return Some(ThemeValue::Theme(theme));
    }
    if let Ok(color) = ConundrumColor::try_from(value.clone()) {
        return Some(ThemeValue::Color(color));
    }
    *error = Some(format!("`{}`: {}", key, value.parse::<PlotTheme>().err().unwrap_or_default()));
    None
}

fn read_colors(props: &ConundrumObject, error: &mut Option<String>) -> Option<Vec<ConundrumColor>> {
    let names: Vec<String> = match props.get_array("colors") {
        Some(array) => array.as_strings()?,
        None => props.get_string("colors", None)
                     .ok()?
                     .0
                     .split(',')
                     .map(|s| s.trim().to_string())
                     .filter(|s| !s.is_empty())
                     .collect(),
    };
    let mut colors = Vec::new();
    for name in names {
        match ConundrumColor::try_from(name.clone()) {
            Ok(color) => colors.push(color),
            Err(_) => *error = Some(format!("`colors`: `{}` isn't a color.", name)),
        }
    }
    Some(colors)
}

impl PlotThemeProps {
    pub fn from_props(props: &ConundrumObject) -> PlotThemeProps {
        let mut error = None;
        let both = read_theme(props, "theme", &mut error);
        let light = read_theme(props, "lightTheme", &mut error);
        let dark = read_theme(props, "darkTheme", &mut error);
        let color = props.get_string("color", None).ok().and_then(|s| match ConundrumColor::try_from(s.0.clone()) {
                                                           Ok(c) => Some(c),
                                                           Err(_) => {
                                                               error = Some(format!("`color`: `{}` isn't a color.", s.0));
                                                               None
                                                           }
                                                       });
        let colors = read_colors(props, &mut error).filter(|c| !c.is_empty());

        let resolve = |mode: Option<&ThemeValue>| -> PlotColorMap {
            let value = mode.or(both.as_ref());
            match value {
                // A color as the theme builds an analogous palette from it.
                Some(ThemeValue::Color(c)) => PlotTheme::Analogous.from_color(c.clone()),
                Some(ThemeValue::Theme(theme)) => match (&colors, &color) {
                    (Some(colors), _) => theme.from_colors(colors.clone()),
                    (None, Some(color)) => theme.from_color(color.clone()),
                    (None, None) => theme.to_colormap(),
                },
                None => match (&colors, &color) {
                    (Some(colors), _) => PlotTheme::Conundrum.from_colors(colors.clone()),
                    (None, Some(color)) => PlotTheme::Analogous.from_color(color.clone()),
                    (None, None) => PlotTheme::Conundrum.to_colormap(),
                },
            }
        };

        PlotThemeProps { light: resolve(light.as_ref()),
                         dark: resolve(dark.as_ref()),
                         error }
    }
}

impl Default for PlotThemeProps {
    fn default() -> Self {
        let map = PlotTheme::Conundrum.to_colormap();
        PlotThemeProps { light: map.clone(),
                         dark: map,
                         error: None }
    }
}
