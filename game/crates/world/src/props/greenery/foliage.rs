//! Из чего сделаны деревья и кусты: трубки веток и плоские карточки с листьями.

use shared::js;
use shared::math::{Vec3, length2};

/// Углы карточки: вдоль и поперёк.
pub(super) const CARD_CORNERS: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
/// Зелень с таким цветом не считается в размер кроны: это пух, семена и листья на земле.
const LOOSE_CODE: f32 = 1.5;

/// Случай от зерна: каждое растение всегда вырастает одинаковым.
#[derive(Debug)]
pub(super) struct Growth(u64);

impl Growth {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn unit(&mut self) -> f64 {
        self.0 = self.0 * 16807 % 2_147_483_647;
        self.0 as f64 / 2_147_483_647.0
    }

    /// От -0.5 до 0.5.
    pub fn wobble(&mut self) -> f64 {
        self.unit() - 0.5
    }

    pub fn vector(&mut self) -> Vec3 {
        let (x, y) = (self.wobble(), self.wobble());
        Vec3::new(x, y, self.wobble())
    }
}

/// Сетка растения.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlantMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<f32>,
    /// Куда от места вершины отходит угол карточки и как сильно его качает ветер.
    pub offsets: Vec<f32>,
    pub indices: Vec<u32>,
    /// Половина листвы для дали, у кустов пусто.
    pub lite_indices: Vec<u32>,
}

/// Одна вершина: место, нормаль, цвет, сдвиг угла с весом ветра.
pub(super) struct Leaf {
    pub place: Vec3,
    pub normal: Vec3,
    pub color: [f64; 4],
    pub offset: [f64; 4],
}

impl PlantMesh {
    pub fn vertex_count(&self) -> usize {
        self.positions.len() / 3
    }

    pub(super) fn add(&mut self, leaf: Leaf) -> u32 {
        self.positions.extend(leaf.place.to_array().map(|part| part as f32));
        self.normals.extend(leaf.normal.to_array().map(|part| part as f32));
        self.colors.extend(leaf.color.map(|part| part as f32));
        self.offsets.extend(leaf.offset.map(|part| part as f32));
        self.vertex_count() as u32 - 1
    }

    pub(super) fn add_quad(&mut self, [a, b, c, d]: [u32; 4], is_in_lite: bool) {
        let faces = [a, b, c, a, c, d];
        self.indices.extend(faces);
        if is_in_lite {
            self.lite_indices.extend(faces);
        }
    }
}

/// Середина и радиус шара вокруг кроны; середина на оси ствола.
pub(super) fn crown_sphere(mesh: &PlantMesh, offsets: &[[f64; 4]], places: &[Vec3]) -> [f64; 2] {
    let (mut low, mut high, mut widest) = (1e9, -1e9, 0.0);
    for ((place, offset), color) in places.iter().zip(offsets).zip(mesh.colors.as_chunks::<4>().0) {
        if color[3] > LOOSE_CODE {
            continue;
        }
        let y = place.y + offset[1];
        low = js::min(low, y);
        high = js::max(high, y);
        widest = js::max(widest, length2(place.x + offset[0], place.z + offset[2]));
    }
    [(low + high) / 2.0, js::max((high - low) / 2.0, widest) * 1.03]
}
