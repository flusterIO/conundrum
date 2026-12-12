use crate::parsers::conundrum::logic::bool::boolean::ConundrumBoolean;

pub struct SerdeDefaults;

impl SerdeDefaults {
    pub fn default_true_cdrm() -> ConundrumBoolean {
        ConundrumBoolean(true)
    }
    pub fn default_false_cdrm() -> ConundrumBoolean {
        ConundrumBoolean(false)
    }
    pub fn default_true() -> bool {
        true
    }
    pub fn default_false() -> bool {
        false
    }
    pub fn default_empty_vec<T>() -> Vec<T> {
        Vec::new()
    }
    pub fn default_none<T>() -> Option<T> {
        None
    }
    pub fn default_zero<T: From<u8>>() -> T {
        T::from(0)
    }
}
