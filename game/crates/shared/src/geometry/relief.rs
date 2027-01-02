use std::ops::BitOr;

use super::{MeshBuilder, Rgb};
use crate::js;

pub const GILT_COLOR: Rgb = [202.0, 146.0, 46.0];

/// Какие грани бруска видны кроме передней.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlabFaces(u8);

impl SlabFaces {
    pub const FRONT_ONLY: Self = Self(0);
    pub const SIDES: Self = Self(1);
    pub const TOP: Self = Self(2);
    pub const BOTTOM: Self = Self(4);
    pub const ALL: Self = Self(7);

    /// Как в TypeScript: 1 бока, 2 верх, 4 низ.
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits & 7)
    }

    const fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for SlabFaces {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Брусок на стене: x это середина, y низ, `back` и `front` глубина.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallSlab {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub back: f64,
    pub front: f64,
    pub color: Rgb,
    pub material: f64,
    pub faces: SlabFaces,
}

impl WallSlab {
    /// Каменный, видны все грани.
    pub const fn new(x: f64, y: f64, width: f64, height: f64, back: f64, front: f64, color: Rgb) -> Self {
        Self { x, y, width, height, back, front, color, material: 15.0, faces: SlabFaces::ALL }
    }

    pub const fn of(self, material: f64) -> Self {
        Self { material, ..self }
    }

    pub const fn showing(self, faces: SlabFaces) -> Self {
        Self { faces, ..self }
    }
}

pub fn add_wall_slab(builder: &mut MeshBuilder, slab: WallSlab) {
    let WallSlab { width, height, back, front, faces, .. } = slab;
    if builder.draws_far() && !builder.is_out_of_range {
        let (largest, smallest) = (js::max(width, height), js::min(width, height));
        if largest < 1.2 || (smallest < 0.35 && largest < 5.0) {
            builder.mute(|mesh| add_slab_faces(mesh, slab, true));
            return;
        }
        if faces != SlabFaces::FRONT_ONLY && front - back < 0.35 {
            add_slab_faces(builder, WallSlab { faces: SlabFaces::FRONT_ONLY, ..slab }, true);
            builder.mute(|mesh| add_slab_faces(mesh, slab, false));
            return;
        }
    }
    add_slab_faces(builder, slab, true);
}

fn add_slab_faces(builder: &mut MeshBuilder, slab: WallSlab, has_front: bool) {
    let WallSlab { x, y, width, height, back, front, color, material, faces } = slab;
    let left = x - width / 2.0;
    let right = x + width / 2.0;
    let top = y + height;
    let mut add = |normal: [f64; 3], corners: [([f64; 3], [f64; 2]); 4]| {
        let quad = corners.map(|(place, uv)| builder.add_vertex(place, normal, material, color, uv));
        builder.add_quad(quad);
    };
    if has_front {
        let corner = |x: f64, y: f64| ([x, y, front], [x, y]);
        add([0.0, 0.0, 1.0], [corner(left, y), corner(right, y), corner(right, top), corner(left, top)]);
    }
    if faces.has(SlabFaces::SIDES) {
        let corner = |x: f64, y: f64, z: f64| ([x, y, z], [z, y]);
        add([1.0, 0.0, 0.0], [corner(right, y, front), corner(right, y, back), corner(right, top, back), corner(right, top, front)]);
        add([-1.0, 0.0, 0.0], [corner(left, y, back), corner(left, y, front), corner(left, top, front), corner(left, top, back)]);
    }
    let corner = |x: f64, y: f64, z: f64| ([x, y, z], [x, z]);
    if faces.has(SlabFaces::TOP) {
        add([0.0, 1.0, 0.0], [corner(left, top, front), corner(right, top, front), corner(right, top, back), corner(left, top, back)]);
    }
    if faces.has(SlabFaces::BOTTOM) {
        add([0.0, -1.0, 0.0], [corner(left, y, back), corner(right, y, back), corner(right, y, front), corner(left, y, front)]);
    }
}

/// Плоский выпуклый многоугольник лицом вперёд.
#[derive(Clone, Copy, Debug)]
pub struct Polygon<'a> {
    pub outline: &'a [[f64; 2]],
    pub z: f64,
    pub color: Rgb,
    pub material: f64,
    /// Рисунок растянут на столько единиц, серединой в середине. Без него метры.
    pub uv_size: Option<[f64; 2]>,
    pub alpha: f64,
}

impl<'a> Polygon<'a> {
    pub const fn new(outline: &'a [[f64; 2]], z: f64, color: Rgb) -> Self {
        Self { outline, z, color, material: 15.0, uv_size: None, alpha: 255.0 }
    }

    pub const fn of(self, material: f64) -> Self {
        Self { material, ..self }
    }

    pub const fn tiled(self, uv_size: [f64; 2]) -> Self {
        Self { uv_size: Some(uv_size), ..self }
    }
}

pub fn add_flat_polygon(builder: &mut MeshBuilder, polygon: Polygon) {
    let Polygon { outline, z, color, material, uv_size, alpha } = polygon;
    let mut min = [1e9; 2];
    let mut max = [-1e9; 2];
    for point in outline {
        for axis in 0..2 {
            min[axis] = js::min(min[axis], point[axis]);
            max[axis] = js::max(max[axis], point[axis]);
        }
    }
    let size = [max[0] - min[0], max[1] - min[1]];
    let vertices: Vec<u32> = outline
        .iter()
        .map(|&[x, y]| {
            let uv =
                uv_size.map_or([x, y], |uv_size| std::array::from_fn(|axis| ([x, y][axis] - min[axis]) / size[axis] * uv_size[axis] - 0.5));
            builder.add_vertex_with_alpha([x, y, z], [0.0, 0.0, 1.0], material, color, uv, alpha)
        })
        .collect();
    let (largest, smallest) = (js::max(size[0], size[1]), js::min(size[0], size[1]));
    if largest < 1.0 || (smallest < 0.3 && largest < 5.0) {
        builder.mute(|mesh| mesh.add_fan(&vertices));
    } else {
        builder.add_fan(&vertices);
    }
}

const GILT_EMBLEM_OUTLINE: [[f64; 2]; 10] = [
    [1.12, -0.25],
    [0.62, 0.2],
    [0.42, 0.95],
    [0.0, 0.72],
    [-0.42, 0.95],
    [-0.62, 0.2],
    [-1.12, -0.25],
    [-0.5, -0.62],
    [0.0, -0.95],
    [0.5, -0.62],
];

/// В TypeScript эмблема получалась, когда цвет был самим массивом `GILT_COLOR`, а такой же цвет из другого места давал овал.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Medallion {
    Oval(Rgb),
    GiltEmblem,
}

/// Выпуклый медальон. Обычно выпуклость 0,1 и 10 граней.
pub fn add_medallion(builder: &mut MeshBuilder, center: [f64; 3], radii: [f64; 2], shape: Medallion, bulge: f64, segments: u32) {
    if builder.draws_far() && !builder.is_out_of_range && radii[0] < 0.9 {
        builder.mute(|mesh| add_medallion(mesh, center, radii, shape, bulge, segments));
        return;
    }
    let [x, y, z] = center;
    let color = match shape {
        Medallion::Oval(color) => color,
        Medallion::GiltEmblem => GILT_COLOR,
    };
    let mut fan = vec![builder.add_vertex([x, y, z + bulge], [0.0, 0.0, 1.0], 15.0, color, [0.0, 0.0])];
    for i in 0..=segments {
        let [dir_x, dir_y] = match shape {
            Medallion::GiltEmblem => GILT_EMBLEM_OUTLINE[i as usize % 10],
            Medallion::Oval(_) => {
                let angle = f64::from(i) / f64::from(segments) * 6.2832;
                [js::cos(angle), js::sin(angle)]
            }
        };
        let place = [x + dir_x * radii[0], y + dir_y * radii[1], z];
        fan.push(builder.add_vertex(place, [dir_x * 0.7, dir_y * 0.7, 0.8], 15.0, color, [0.0, 0.0]));
    }
    builder.add_fan(&fan);
}
