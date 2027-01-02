//! Данные одной строкой байтов: так они ходят между страницей и её воркерами.

use wincode::config::{Configuration, PREALLOCATION_SIZE_LIMIT_DISABLED, deserialize, serialize};
use wincode::{SchemaRead, SchemaWrite};

/// Картинки плиток больше обычного предела в 4 МБ.
pub type Wrapping = Configuration<true, PREALLOCATION_SIZE_LIMIT_DISABLED>;

/// Посылка испорчена или собрана другой сборкой игры.
#[derive(Debug)]
pub struct BadParcel(String);

impl std::fmt::Display for BadParcel {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "посылка испорчена: {}", self.0)
    }
}

impl std::error::Error for BadParcel {}

pub fn pack<T: SchemaWrite<Wrapping, Src = T>>(value: &T) -> Result<Vec<u8>, BadParcel> {
    serialize(value, Wrapping::new()).map_err(|error| BadParcel(error.to_string()))
}

pub fn unpack<'a, T: SchemaRead<'a, Wrapping, Dst = T>>(bytes: &'a [u8]) -> Result<T, BadParcel> {
    deserialize(bytes, Wrapping::new()).map_err(|error| BadParcel(error.to_string()))
}
