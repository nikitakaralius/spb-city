//! Сборщик шейдеров: из пары текстов игры с `#ifdef`, `uniform`, `in` и `out` получаются готовые модули WGSL.

mod compose;
mod numbers;
mod source;

pub use compose::{ImageKind, Input, Integer, Picture, ShaderTexts, Shaders, compose_shaders, place_shared, read_shader};
pub use numbers::{Field, Kind, Value, place_fields, size_of};
pub use source::{Declaration, Declarations, read_declarations, resolve_conditions};
