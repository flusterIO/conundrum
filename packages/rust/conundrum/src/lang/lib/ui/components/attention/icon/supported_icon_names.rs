use std::sync::LazyLock;

use lucide_icons::Icon;
use serde::{
    Deserialize, Deserializer,
    de::{
        Error as _, Visitor,
        value::{Error, StrDeserializer},
    },
    forward_to_deserialize_any,
};

/// Every icon that can be used as an `icon` property, in alphabetical order. Includes the older
/// names Lucide still accepts, like `alert-circle` for `circle-alert`.
///
/// `lucide_icons` has no list of its icons, but its `Deserialize` implementation knows all of
/// them. Reading them from there keeps this matching the icons that are really available when the
/// crate is updated.
pub static SUPPORTED_ICONS: LazyLock<Vec<Icon>> = LazyLock::new(|| {
    let mut variants: &'static [&'static str] = &[];
    // Always an error: `VariantNames` only records the names it's offered.
    let _ = Icon::deserialize(VariantNames(&mut variants));
    variants.iter().filter_map(|name| Icon::deserialize(StrDeserializer::<Error>::new(name)).ok()).collect()
});

/// The icons whose name contains every word of the query, in any order, so `arrow left` finds
/// `arrow-big-left`. An empty query finds all of them.
pub fn search_supported_icons(query: &str) -> Vec<Icon> {
    let query = query.to_lowercase();
    let words: Vec<&str> =
        query.split(|c: char| c.is_whitespace() || c == '-' || c == '_').filter(|w| !w.is_empty()).collect();
    SUPPORTED_ICONS.iter()
                   .filter(|icon| {
                       let name = icon.to_string();
                       words.iter().all(|word| name.contains(word))
                   })
                   .copied()
                   .collect()
}

/// A deserializer that records the variant names of the enum being deserialized.
struct VariantNames<'a>(&'a mut &'static [&'static str]);

impl<'de> Deserializer<'de> for VariantNames<'_> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::custom("only reads the names of an enum's variants"))
    }

    fn deserialize_enum<V: Visitor<'de>>(self,
                                         _: &'static str,
                                         variants: &'static [&'static str],
                                         visitor: V)
                                         -> Result<V::Value, Error> {
        *self.0 = variants;
        self.deserialize_any(visitor)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_icon_is_accepted_by_name() {
        assert!(SUPPORTED_ICONS.len() > 2000, "Only found {} icons", SUPPORTED_ICONS.len());
        for icon in SUPPORTED_ICONS.iter() {
            let found = Icon::try_from(icon.to_string().as_str()).expect("Accepts the listed name");
            assert_eq!(found.unicode(), icon.unicode());
        }
    }

    #[test]
    fn searches_by_every_word() {
        let names = |query: &str| search_supported_icons(query).iter().map(|i| i.to_string()).collect::<Vec<_>>();
        assert!(names("rocket").contains(&"rocket".to_string()));
        assert!(names("Left Arrow").contains(&"arrow-big-left".to_string()));
        assert!(names("alert-circle").contains(&"alert-circle".to_string()), "Finds older names");
        assert!(names("not an icon").is_empty());
        assert_eq!(names("").len(), SUPPORTED_ICONS.len());
    }
}
