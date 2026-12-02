#[cfg(feature = "db")]
use arrow_schema::{DataType, Field, Fields};
use serde::{Deserialize, Serialize};

#[cfg(feature = "db")]
use crate::ecosystem::db::db_traits::db_field::DatabaseField;
use crate::{
    lang::lib::ui::ui_types::emphasis::emphasis_model::Emphasis,
    output::html::web_specific_traits::css_value_representable::CSSInlineHtmlValuePairRepresentable,
    parsers::conundrum::color::{color_pair::ColorPair, conundrum_color::ConundrumColor},
};

#[derive(Clone, Serialize, Deserialize, Debug, fake::Dummy, specta::Type)]
pub struct ColorSchemeGroup<T> {
    pub light: T,
    pub dark: T,
}

#[cfg(feature = "db")]
impl<T: DatabaseField> DatabaseField for ColorSchemeGroup<T> {
    fn field_definition(field_key: &'static str, nullable: bool) -> Field {
        Field::new(
            field_key,
            DataType::Struct(Fields::from(vec![
                T::field_definition("light", true),
                T::field_definition("dark", true),
            ])),
            nullable,
        )
    }
}

impl<T> ColorSchemeGroup<T> {
    pub fn new(light: T, dark: T) -> Self {
        Self { light, dark }
    }
}

impl From<Emphasis> for ColorSchemeGroup<ColorPair<ConundrumColor>> {
    fn from(value: Emphasis) -> Self {
        let res = value.as_inline_style_value_group();
        ColorSchemeGroup {
            light: res.clone(),
            dark: res.clone(),
        }
    }
}

pub type ConundrumCompleteColor = ColorSchemeGroup<ColorPair<ConundrumColor>>;
