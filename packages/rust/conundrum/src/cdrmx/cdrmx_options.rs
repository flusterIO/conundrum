use crate::{
    parsers::conundrum::logic::{bool::boolean::ConundrumBoolean, object::object::ConundrumObject},
    utils::serde_utils::SerdeDefaults,
};

#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct CDRMXOptions {
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub default_allow_overflow_x: ConundrumBoolean,
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub default_allow_overflow_y: ConundrumBoolean,
    #[serde(default = "SerdeDefaults::default_zero")]
    pub initial_slide_index: i32,
}

impl From<ConundrumObject> for CDRMXOptions {
    fn from(value: ConundrumObject) -> Self {
        let initial_slide_index = value
            .get_number("index", None)
            .map(|x| {
                let n: Option<i32> = x.as_integer::<i64>().map(|l| l as i32).ok();
                n
            })
            .ok()
            .flatten()
            .unwrap_or_default();
        CDRMXOptions {
            default_allow_overflow_x: value.get_boolean("overflowX", None).unwrap_or_default(),
            default_allow_overflow_y: value.get_boolean("overflowY", None).unwrap_or_default(),
            initial_slide_index,
        }
    }
}

impl CDRMXOptions {
    pub fn get_html_data_attrs(&self) -> String {
        let mut attrs = Vec::new();
        attrs.push(format!("data-index={{{}}}", self.initial_slide_index));
        attrs.join(" ")
    }
    pub fn get_css_classes(&self, is_presentation_mode: &bool) -> String {
        let classes = Vec::new();
        tw_merge::merge::tw_merge_slice(&classes)
    }
}
