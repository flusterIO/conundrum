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

impl ThemeValue {
    fn parse(value: String) -> Result<ThemeValue, String> {
        let problem = match value.parse::<PlotTheme>() {
            Ok(theme) => return Ok(ThemeValue::Theme(theme)),
            Err(problem) => problem,
        };
        ConundrumColor::try_from(value).map(ThemeValue::Color).map_err(|_| problem)
    }

    /// The colors when no `color` or `colors` is given.
    fn to_colormap(&self) -> PlotColorMap {
        match self {
            ThemeValue::Theme(theme) => theme.to_colormap(),
            // A color as the theme builds an analogous palette from it.
            ThemeValue::Color(color) => PlotTheme::Analogous.from_color(color.clone()),
        }
    }
}

fn read_theme(props: &ConundrumObject, key: &str, error: &mut Option<String>) -> Option<ThemeValue> {
    let value = props.get_string(key, None).ok()?.0;
    ThemeValue::parse(value).map_err(|problem| *error = Some(format!("`{}`: {}", key, problem))).ok()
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
                Some(ThemeValue::Theme(theme)) => match (&colors, &color) {
                    (Some(colors), _) => theme.from_colors(colors.clone()),
                    (None, Some(color)) => theme.from_color(color.clone()),
                    (None, None) => theme.to_colormap(),
                },
                Some(value) => value.to_colormap(),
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

    /// From `lightTheme` and `darkTheme` alone. One that can't be read gives its mode the default
    /// colors.
    pub fn from_modes(light: String, dark: String) -> PlotThemeProps {
        let mut error = None;
        let mut resolve = |value: String| match ThemeValue::parse(value) {
            Ok(value) => value.to_colormap(),
            Err(problem) => {
                error = Some(problem);
                PlotTheme::default().to_colormap()
            }
        };
        let (light, dark) = (resolve(light), resolve(dark));
        PlotThemeProps { light, dark, error }
    }

    /// The series colors of both modes, as `<cdrm-network theme="…">` takes them:
    /// `{"light": […], "dark": […]}`.
    pub fn colorways_json(&self) -> String {
        serde_json::json!({ "light": self.light.colorway, "dark": self.dark.colorway }).to_string()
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
