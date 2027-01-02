//! Числа шейдеров за одну отправку и то, как значения игры ложатся на свои места.

use crate::scene::{Uniform, UniformValue};
use crate::wgsl::{Field, Kind, Value};
use shared::js;

/// Куски начинаются с шага, которого требует видеокарта. Дробные лежат своими битами.
pub struct NumberList {
    pub words: Vec<u32>,
    step: usize,
}

impl NumberList {
    /// alignment: шаг в байтах.
    pub fn new(alignment: u32) -> Self {
        Self { words: Vec::new(), step: (alignment as usize / 4).max(4) }
    }

    pub fn clear(&mut self) {
        self.words.clear();
    }

    fn end(&self, size: usize) -> usize {
        (self.words.len() + size.max(4)).next_multiple_of(self.step)
    }

    /// Место под кусок такой длины, заполненное нулями: мусор в числе повторов цикла вешает видеокарту.
    pub fn take(&mut self, size: usize) -> usize {
        let start = self.words.len();
        self.words.resize(self.end(size), 0);
        start
    }

    /// Ещё один такой же кусок вместе с числами.
    pub fn copy(&mut self, from: usize, size: usize) -> usize {
        let start = self.take(size);
        self.words.copy_within(from..from + size, start);
        start
    }
}

fn write_list(to: &mut [u32], kind: Kind, list: impl IntoIterator<Item = f64>) {
    let width = kind.width();
    for (i, value) in list.into_iter().take(width).enumerate() {
        let at = if kind == Kind::Mat3 { i + i / 3 } else { i };
        to[at] = if kind.is_whole() { js::int32(value) as u32 } else { (value as f32).to_bits() };
    }
}

fn write_each<T: Copy, const N: usize>(to: &mut [u32], kind: Kind, count: usize, list: &[T], read: impl Fn(T) -> [f64; N]) {
    let step = step_of(kind);
    for (i, &value) in list.iter().take(count).enumerate() {
        write_list(&mut to[i * step..], kind, read(value));
    }
}

/// Сколько чисел занимает элемент массива.
fn step_of(kind: Kind) -> usize {
    match kind {
        Kind::Mat4 => 16,
        Kind::Mat3 => 12,
        _ => 4,
    }
}

/// Кладёт значение игры на его место в куске.
pub fn write_value(words: &mut [u32], start: usize, &Field { kind, count, offset, .. }: &Field, value: &UniformValue) {
    let to = &mut words[start + offset..];
    match value {
        UniformValue::Texture(_) => {}
        UniformValue::Number(value) => write_list(to, kind, [*value]),
        UniformValue::Vec2(value) => write_list(to, kind, value.to_array()),
        UniformValue::Vec3(value) => write_list(to, kind, value.to_array()),
        UniformValue::Vec4(value) => write_list(to, kind, value.to_array()),
        UniformValue::Mat3(value) => write_list(to, kind, value.elements),
        UniformValue::Mat4(value) => write_list(to, kind, value.elements),
        UniformValue::Numbers(list) if count == 0 => write_list(to, kind, list.iter().copied().map(f64::from)),
        UniformValue::Numbers(list) => {
            for (i, part) in list.chunks_exact(kind.width()).take(count).enumerate() {
                write_list(&mut to[i * step_of(kind)..], kind, part.iter().copied().map(f64::from));
            }
        }
        UniformValue::Vecs2(list) => write_each(to, kind, count, list, |value| value.to_array()),
        UniformValue::Vecs3(list) => write_each(to, kind, count, list, |value| value.to_array()),
        UniformValue::Vecs4(list) => write_each(to, kind, count, list, |value| value.to_array()),
        UniformValue::Mats4(list) => write_each(to, kind, count, list, |value| value.elements),
    }
}

/// Вид значения игры на языке шейдеров; None у картинок.
pub fn describe_value(name: &str, value: &Uniform) -> Option<Value> {
    let (kind, count) = match &*value.read() {
        UniformValue::Number(_) => (Kind::Float, 0),
        UniformValue::Vec2(_) => (Kind::Vec2, 0),
        UniformValue::Vec3(_) => (Kind::Vec3, 0),
        UniformValue::Vec4(_) => (Kind::Vec4, 0),
        UniformValue::Mat3(_) => (Kind::Mat3, 0),
        UniformValue::Mat4(_) => (Kind::Mat4, 0),
        UniformValue::Numbers(list) => (Kind::Float, list.len()),
        UniformValue::Vecs2(list) => (Kind::Vec2, list.len()),
        UniformValue::Vecs3(list) => (Kind::Vec3, list.len()),
        UniformValue::Vecs4(list) => (Kind::Vec4, list.len()),
        UniformValue::Mats4(list) => (Kind::Mat4, list.len()),
        UniformValue::Texture(_) => return None,
    };
    Some(Value { name: name.to_owned(), kind, count })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::math::{Mat3, Vec2};

    fn field(kind: Kind, count: usize, offset: usize) -> Field {
        Field { name: "uM".into(), kind, count, offset }
    }

    fn floats(words: &[u32]) -> Vec<f32> {
        words.iter().copied().map(f32::from_bits).collect()
    }

    #[test]
    fn take_reused_memory_is_zeroed() {
        // Arrange
        let mut list = NumberList::new(256);
        let start = list.take(8);
        list.words[start..start + 8].fill(1_000_000_000);
        list.clear();

        // Act
        let again = list.take(8);

        // Assert
        assert_eq!(list.words[again..again + 8], [0; 8]);
    }

    #[test]
    fn write_value_integer_kind_stores_whole_number() {
        // Arrange
        let mut words = [0; 4];

        // Act
        write_value(&mut words, 0, &field(Kind::Int, 0, 1), &12.into());

        // Assert
        assert_eq!(words, [0, 12, 0, 0]);
    }

    #[test]
    fn write_value_matrix3_pads_columns() {
        // Arrange
        let mut words = [0; 12];
        let matrix = Mat3 { elements: [1., 2., 3., 4., 5., 6., 7., 8., 9.] };

        // Act
        write_value(&mut words, 0, &field(Kind::Mat3, 0, 0), &matrix.into());

        // Assert
        assert_eq!(floats(&words), [1., 2., 3., 0., 4., 5., 6., 0., 7., 8., 9., 0.]);
    }

    #[test]
    fn write_value_flat_and_listed_vectors_land_the_same() {
        // Arrange
        let (mut flat, mut listed) = ([0; 8], [0; 8]);
        let field = field(Kind::Vec2, 2, 0);

        // Act
        write_value(&mut flat, 0, &field, &vec![1., 2., 3., 4.].into());
        write_value(&mut listed, 0, &field, &vec![Vec2::new(1., 2.), Vec2::new(3., 4.)].into());

        // Assert
        assert_eq!(floats(&flat), [1., 2., 0., 0., 3., 4., 0., 0.]);
        assert_eq!(flat, listed);
    }
}
