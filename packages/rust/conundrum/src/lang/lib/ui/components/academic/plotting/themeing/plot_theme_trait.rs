use crate::parsers::conundrum::color::conundrum_color::ConundrumColor;

pub struct REPLACE_ME_WITH_COLOR_MAP_PLOTTLY_EXPECTS {}

pub trait PlotThemeTrait {
    fn to_colormap(&self) -> REPLACE_ME_WITH_COLOR_MAP_PLOTTLY_EXPECTS;
    /// Accepts an arbitrary color from a plot parameter and converts it to a unique color map.
    /// Add support for different color templates here if possible.
    fn from_color(&self, color: ConundrumColor) -> REPLACE_ME_WITH_COLOR_MAP_PLOTTLY_EXPECTS;

    /// Accepts an arbitrary vector of colors from a plot parameter and converts it to a unique color map.
    /// Add support for different color templates here if possible.
    fn from_colors(&self, colors: Vec<ConundrumColor>)
    -> REPLACE_ME_WITH_COLOR_MAP_PLOTTLY_EXPECTS;
}
