use crate::{
    parsers::conundrum::logic::{bool::boolean::ConundrumBoolean, object::object::ConundrumObject},
    utils::serde_utils::SerdeDefaults,
};

#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum ForcedColorScheme {
    Light,
    Dark,
}

/// The properties of a `<CDRMXSlide>`.
#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct CDRMXSlideOptions {
    /// `overflowX`: the slide scrolls sideways when its content is too wide, instead of clipping it.
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub allow_overflow_x: ConundrumBoolean,
    /// `overflowY`: the slide scrolls when its content is too tall.
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub allow_overflow_y: ConundrumBoolean,
    /// `dark` or `light`: the slide keeps that color scheme whatever the app's.
    #[serde(default = "SerdeDefaults::default_none")]
    pub force_color_scheme: Option<ForcedColorScheme>,
    /// `center` (or `centerContent`): the content sits in the middle of the slide, for title and
    /// section slides. Otherwise it starts at the top left.
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub center_body: ConundrumBoolean,
    /// `duration`: the presentation moves to the next slide after this many seconds.
    #[serde(default = "SerdeDefaults::default_none")]
    pub duration: Option<i32>,
}

impl From<ConundrumObject> for CDRMXSlideOptions {
    fn from(value: ConundrumObject) -> Self {
        let mut force_color_scheme: Option<ForcedColorScheme> = None;
        if value.get_boolean("dark", None).is_ok_and(|x| x.0) {
            force_color_scheme = Some(ForcedColorScheme::Dark);
        } else if value.get_boolean("light", None).is_ok_and(|x| x.0) {
            force_color_scheme = Some(ForcedColorScheme::Light);
        }

        let duration: Option<i32> =
            value.get_int::<i64>("duration", None).ok().filter(|d| *d > 0).map(|x| x.min(i32::MAX as i64) as i32);
        let center = ["center", "centerContent"].iter().any(|key| value.get_boolean(key, None).is_ok_and(|b| b.0));

        CDRMXSlideOptions { allow_overflow_x: value.get_boolean("overflowX", None).unwrap_or_default(),
                            allow_overflow_y: value.get_boolean("overflowY", None).unwrap_or_default(),
                            force_color_scheme,
                            center_body: ConundrumBoolean(center),
                            duration }
    }
}

impl CDRMXSlideOptions {
    /// The slide's attributes, each with a leading space, for the HTML element.
    pub fn html_attributes(&self) -> String {
        let mut attrs: Vec<String> = Vec::new();
        if self.center_body.0 {
            attrs.push(String::from(" data-center"));
        }
        if self.allow_overflow_x.0 {
            attrs.push(String::from(" data-overflow-x"));
        }
        if self.allow_overflow_y.0 {
            attrs.push(String::from(" data-overflow-y"));
        }
        if let Some(d) = self.duration {
            attrs.push(format!(" data-duration=\"{}\"", d));
        }
        match self.force_color_scheme {
            Some(ForcedColorScheme::Dark) => attrs.push(String::from(" class=\"dark\"")),
            Some(ForcedColorScheme::Light) => attrs.push(String::from(" class=\"light\"")),
            None => {}
        }
        attrs.concat()
    }
}
