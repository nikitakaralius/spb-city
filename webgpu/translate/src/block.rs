//! Раскладка чисел в буфере по правилам std140.

use serde::{Deserialize, Serialize};

/// Число, вектор или матрица шейдера; `count` больше нуля у массива.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub kind: String,
    pub count: usize,
    /// место в буфере, в числах по 4 байта
    pub offset: usize,
}

/// Выравнивание и длина значения в числах по 4 байта.
fn shape(kind: &str) -> (usize, usize) {
    match kind {
        "mat4" => (4, 16),
        "mat3" => (4, 12),
        "vec4" | "ivec4" | "uvec4" => (4, 4),
        "vec3" | "ivec3" | "uvec3" => (4, 3),
        "vec2" | "ivec2" | "uvec2" => (2, 2),
        _ => (1, 1),
    }
}

/// Расставляет значения: имя, вид, длина массива (0, если это не массив).
pub fn place<'a>(values: impl IntoIterator<Item = (&'a str, &'a str, usize)>) -> Vec<Field> {
    let mut next = 0usize;
    let mut fields = Vec::new();
    for (name, kind, count) in values {
        let (align, length) = shape(kind);
        let (align, length) = if count > 0 { (4, length.next_multiple_of(4) * count) } else { (align, length) };
        let offset = next.next_multiple_of(align);
        next = offset + length;
        fields.push(Field { name: name.into(), kind: kind.into(), count, offset });
    }
    fields
}

/// Размер буфера в числах по 4 байта.
pub fn size(fields: &[Field]) -> usize {
    let end = |field: &Field| {
        let length = shape(&field.kind).1;
        field.offset + if field.count > 0 { length.next_multiple_of(4) * field.count } else { length }
    };
    fields.iter().map(end).max().unwrap_or(0).next_multiple_of(4)
}

/// Объявление буфера на GLSL.
pub fn declare(block: &str, set: u32, fields: &[Field]) -> String {
    if fields.is_empty() {
        return String::new();
    }
    let lines: String = fields
        .iter()
        .map(|Field { name, kind, count, .. }| if *count > 0 { format!("{kind} {name}[{count}];") } else { format!("{kind} {name};") })
        .collect();
    format!("layout(std140,set={set},binding=0) uniform {block}{{{lines}}};\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_number_after_vec3_takes_its_tail() {
        let fields = place([("a", "vec3", 0), ("b", "float", 0), ("c", "vec2", 0), ("d", "mat4", 0)]);

        assert_eq!(fields.iter().map(|field| field.offset).collect::<Vec<_>>(), [0, 3, 4, 8]);
    }

    #[test]
    fn place_array_gives_every_item_sixteen_bytes() {
        let fields = place([("a", "float", 3), ("b", "float", 0)]);

        assert_eq!((fields[1].offset, size(&fields)), (12, 16));
    }
}
