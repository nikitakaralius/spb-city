use std::fmt::Write;

/// Вид числа, вектора или матрицы в шейдере.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Float,
    Int,
    Uint,
    Vec2,
    Vec3,
    Vec4,
    IVec2,
    IVec3,
    IVec4,
    UVec2,
    UVec3,
    UVec4,
    Mat3,
    Mat4,
}

const TYPES: [(Kind, &str); 14] = [
    (Kind::Float, "f32"),
    (Kind::Int, "i32"),
    (Kind::Uint, "u32"),
    (Kind::Vec2, "vec2f"),
    (Kind::Vec3, "vec3f"),
    (Kind::Vec4, "vec4f"),
    (Kind::IVec2, "vec2i"),
    (Kind::IVec3, "vec3i"),
    (Kind::IVec4, "vec4i"),
    (Kind::UVec2, "vec2u"),
    (Kind::UVec3, "vec3u"),
    (Kind::UVec4, "vec4u"),
    (Kind::Mat3, "mat3x3f"),
    (Kind::Mat4, "mat4x4f"),
];

impl Kind {
    pub fn of_type(name: &str) -> Option<Kind> {
        TYPES.iter().find(|(_, known)| *known == name).map(|(kind, _)| *kind)
    }

    pub fn type_name(self) -> &'static str {
        TYPES[self as usize].1
    }

    /// Сколько чисел в одном значении, без дополнения столбцов.
    pub fn width(self) -> usize {
        match self {
            Kind::Float | Kind::Int | Kind::Uint => 1,
            Kind::Vec2 | Kind::IVec2 | Kind::UVec2 => 2,
            Kind::Vec3 | Kind::IVec3 | Kind::UVec3 => 3,
            Kind::Vec4 | Kind::IVec4 | Kind::UVec4 => 4,
            Kind::Mat3 => 9,
            Kind::Mat4 => 16,
        }
    }

    pub fn is_whole(self) -> bool {
        !matches!(self, Kind::Float | Kind::Vec2 | Kind::Vec3 | Kind::Vec4 | Kind::Mat3 | Kind::Mat4)
    }

    /// Выравнивание и длина в числах по 4 байта.
    fn shape(self) -> (usize, usize) {
        match self {
            Kind::Mat4 => (4, 16),
            Kind::Mat3 => (4, 12),
            _ => (if self.width() > 2 { 4 } else { self.width() }, self.width()),
        }
    }

    /// Элемент массива занимает не меньше четырёх чисел, поэтому короткие значения шейдер видит векторами из четырёх.
    fn item_type(self) -> &'static str {
        match self {
            Kind::Mat3 | Kind::Mat4 => self.type_name(),
            Kind::Int | Kind::IVec2 | Kind::IVec3 | Kind::IVec4 => "vec4i",
            _ => "vec4f",
        }
    }
}

/// Значение без места в буфере.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub name: String,
    pub kind: Kind,
    /// длина массива, 0 у одиночного значения
    pub count: usize,
}

/// Место числа, вектора или матрицы в буфере.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    /// длина массива, 0 у одиночного значения
    pub count: usize,
    /// в числах по 4 байта
    pub offset: usize,
}

fn length_of(kind: Kind, count: usize) -> usize {
    let length = kind.shape().1;
    if count > 0 { length.next_multiple_of(4) * count } else { length }
}

/// Расставляет значения в буфере так, как их читает видеокарта.
pub fn place_fields(values: impl IntoIterator<Item = Value>) -> Vec<Field> {
    let mut next = 0usize;
    let place = |Value { name, kind, count }| {
        let offset = next.next_multiple_of(if count > 0 { 4 } else { kind.shape().0 });
        next = offset + length_of(kind, count);
        Field { name, kind, count, offset }
    };
    values.into_iter().map(place).collect()
}

/// Размер буфера в числах.
pub fn size_of(fields: &[Field]) -> usize {
    fields.iter().map(|field| field.offset + length_of(field.kind, field.count)).max().unwrap_or(0).next_multiple_of(4)
}

pub(super) fn declare_fields(name: &str, fields: &[Field]) -> String {
    let mut text = format!("struct {name} {{\n");
    for Field { name, kind, count, .. } in fields {
        let written = if *count > 0 {
            writeln!(text, "  {name}: array<{}, {count}>,", kind.item_type())
        } else {
            writeln!(text, "  {name}: {},", kind.type_name())
        };
        written.expect("строка пишется всегда");
    }
    text.push_str("}\n");
    text
}

/// Читает тип из шейдера: `vec3f` или `array<vec2f, 6>`.
pub(super) fn read_type(ty: &str) -> Option<(Kind, usize)> {
    let Some((item, count)) = ty.strip_prefix("array<").and_then(|ty| ty.strip_suffix('>')).and_then(|ty| ty.split_once(',')) else {
        return Some((Kind::of_type(ty)?, 0));
    };
    Some((Kind::of_type(item)?, count.trim_start().parse().ok()?))
}
