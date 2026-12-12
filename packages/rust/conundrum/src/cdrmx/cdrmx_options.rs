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
    pub initial_slide_index: i64,
}

impl From<ConundrumObject> for CDRMXOptions {
    fn from(value: ConundrumObject) -> Self {
        CDRMXOptions {
            default_allow_overflow_x: value.get_boolean("overflowX", None).unwrap_or_default(),
            default_allow_overflow_y: value.get_boolean("overflowY", None).unwrap_or_default(),
            initial_slide_index: value.get_number("index", None).and_then(|x| {
                match x {
                    crate::parsers::conundrum::logic::number::conundrum_number::ConundrumNumber::Int(n) => {
                        Ok( n.0 )
                    }
                    _ => Err(crate::lang::runtime::state::conundrum_error_variant::ConundrumErrorVariant::KeyNotFound)
                }
            }).unwrap_or_default(),
        }
    }
}
