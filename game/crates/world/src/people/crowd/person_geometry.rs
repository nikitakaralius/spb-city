use shared::js::{to_i8, to_u8};

use crate::people::mesh_builder::PersonMesh;

/// Чисел на одного человека: пять четвёрок `iA`..`iE`.
pub const PERSON_NUMBERS: usize = 20;

/// Модель человека, упакованная для видеокарты.
#[derive(Clone, Debug, PartialEq)]
pub struct PersonGeometry {
    pub positions: Vec<[f32; 3]>,
    /// Нормаль в байтах со знаком.
    pub normals: Vec<[i8; 4]>,
    /// Цвет, материал, затенение, номер вещи.
    pub parts: Vec<[u8; 4]>,
    /// Две кости, доля второй, признак детской головы.
    pub bones: Vec<[u8; 4]>,
    pub indices: Vec<u16>,
    /// Сколько индексов без зонтов.
    pub dry: Option<usize>,
}

impl PersonGeometry {
    pub fn new(mesh: &PersonMesh, is_kid: bool) -> Self {
        let parts = mesh.paint.iter().map(|paint| [paint.slot as u8, paint.material as u8, to_u8(paint.shade * 255.0), paint.part]);
        let bones = mesh.bones.iter().zip(&mesh.positions).map(|(&[first, second, share], position)| {
            let is_head = first == 2.0 || (second == 2.0 && share > 0.5);
            [to_u8(first), to_u8(second), to_u8(share * 255.0), u8::from(is_kid && is_head && position[1] > 1.5)]
        });
        Self {
            positions: mesh.positions.iter().map(|point| point.map(|part| part as f32)).collect(),
            normals: mesh.normals.iter().map(|&[x, y, z]| [to_i8(x * 127.0), to_i8(y * 127.0), to_i8(z * 127.0), 0]).collect(),
            parts: parts.collect(),
            bones: bones.collect(),
            indices: mesh.indices.iter().map(|&index| index as u16).collect(),
            dry: mesh.dry,
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}
