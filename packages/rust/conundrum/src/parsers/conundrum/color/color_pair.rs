#[cfg(feature = "db")]
use crate::ecosystem::db::db_traits::db_field::DatabaseField;
#[cfg(feature = "db")]
use arrow_schema::{DataType, Field, Fields};
use fake::Dummy;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, Dummy, specta::Type)]
pub struct ColorPair<T>
where
    T: Clone,
{
    pub background: T,
    pub foreground: T,
}

#[cfg(feature = "db")]
impl<T: Clone + DatabaseField> DatabaseField for ColorPair<T> {
    fn field_definition(field_key: &'static str, nullable: bool) -> Field {
        Field::new(
            field_key,
            DataType::Struct(Fields::from(vec![
                T::field_definition("background", true),
                T::field_definition("foreground", true),
            ])),
            nullable,
        )
    }
}
