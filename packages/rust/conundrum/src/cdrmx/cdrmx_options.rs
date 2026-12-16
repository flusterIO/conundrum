use crate::{
    parsers::conundrum::logic::{bool::boolean::ConundrumBoolean, object::object::ConundrumObject},
    utils::serde_utils::SerdeDefaults,
};

/// The properties of a `<CDRMXPresentation>`.
#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct CDRMXOptions {
    /// `overflowX`: every slide scrolls sideways when its content is too wide, instead of
    /// clipping it. A slide can also set it for itself.
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub default_allow_overflow_x: ConundrumBoolean,
    /// `overflowY`: every slide scrolls when its content is too tall.
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub default_allow_overflow_y: ConundrumBoolean,
    /// `index`: the zero based slide shown first.
    #[serde(default = "SerdeDefaults::default_zero")]
    pub initial_slide_index: i32,
}

impl From<ConundrumObject> for CDRMXOptions {
    fn from(value: ConundrumObject) -> Self {
        let initial_slide_index = value.get_int::<i64>("index", None).map(|n| n.max(0) as i32).unwrap_or_default();
        CDRMXOptions { default_allow_overflow_x: value.get_boolean("overflowX", None).unwrap_or_default(),
                       default_allow_overflow_y: value.get_boolean("overflowY", None).unwrap_or_default(),
                       initial_slide_index }
    }
}

impl CDRMXOptions {
    /// The presentation's attributes, each with a leading space, for the HTML element.
    pub fn html_attributes(&self, slide_count: usize) -> String {
        let last = slide_count.saturating_sub(1) as i32;
        let mut attrs = vec![format!(" data-initial-index=\"{}\"", self.initial_slide_index.min(last).max(0)),
                             format!(" data-slide-count=\"{}\"", slide_count)];
        if self.default_allow_overflow_x.0 {
            attrs.push(String::from(" data-overflow-x"));
        }
        if self.default_allow_overflow_y.0 {
            attrs.push(String::from(" data-overflow-y"));
        }
        attrs.concat()
    }
}
