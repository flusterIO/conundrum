use std::sync::Arc;

use arrow_schema::{DataType, Field};

use crate::ecosystem::db::db_traits::db_field::DatabaseField;

impl<T: DatabaseField> DatabaseField for Vec<T> {
    fn field_definition(field_key: &'static str, nullable: bool) -> Field {
        Field::new(
            field_key,
            DataType::List(Arc::new(T::field_definition("item", true))),
            nullable,
        )
    }
}
