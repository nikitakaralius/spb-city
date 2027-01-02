use std::f64::consts::PI;

use shared::geometry::{LatheOptions, LatticePanel, Medallion, MeshBuilder, Rgb, SlabFaces, TubeOptions, WallSlab};
use shared::js;

pub const DEGREES_PER_RADIAN: f64 = 180.0 / PI;

pub const GRANITE: f64 = 2.0;
pub const ROOF_COPPER: f64 = 3.0;
/// Плоский узор решётки с дырами.
const LATTICE: f64 = 10.0;
pub const GILT: f64 = 11.0;
pub const PLASTER: f64 = 15.0;
pub const RED_GRANITE: f64 = 16.0;
pub const PAINTED_METAL: f64 = 17.0;
pub const GLASS: f64 = 18.0;
pub const DARK_METAL: f64 = 23.0;

/// Какие грани бруска видны.
pub const WITH_SIDES: SlabFaces = SlabFaces::SIDES;
pub const FRONT_AND_TOP: SlabFaces = SlabFaces::from_bits(3);
pub const ALL_FACES: SlabFaces = SlabFaces::ALL;

/// Ставит начало координат в середину отрезка, x вдоль него. Отвечает длиной отрезка.
pub fn place_along(mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2]) -> f64 {
    let heading = js::atan2(end[1] - start[1], end[0] - start[0]) * DEGREES_PER_RADIAN;
    mesh.at((start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0, heading);
    distance(start, end)
}

pub fn distance(start: [f64; 2], end: [f64; 2]) -> f64 {
    js::hypot(&[end[0] - start[0], end[1] - start[1]])
}

/// Место `part` пути от начала до конца.
pub fn between(start: [f64; 2], end: [f64; 2], part: f64) -> [f64; 2] {
    [start[0] + (end[0] - start[0]) * part, start[1] + (end[1] - start[1]) * part]
}

pub fn add_slab(
    mesh: &mut MeshBuilder,
    [x, y]: [f64; 2],
    [width, height]: [f64; 2],
    [back, front]: [f64; 2],
    color: Rgb,
    faces: SlabFaces,
) {
    shared::geometry::add_wall_slab(mesh, WallSlab::new(x, y, width, height, back, front, color).showing(faces));
}

pub fn add_turned(mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], profile: &[[f64; 2]], material: f64, color: Rgb, segments: u32) {
    mesh.lathe(x, y, z, profile, material, color, LatheOptions::segments(segments));
}

pub fn add_relief(mesh: &mut MeshBuilder, center: [f64; 3], radii: [f64; 2], color: Rgb, bulge: f64, segments: u32) {
    shared::geometry::add_medallion(mesh, center, radii, Medallion::Oval(color), bulge, segments);
}

pub fn tube_of(segments: u32, steps: Option<u32>) -> TubeOptions {
    TubeOptions { segments: Some(segments), steps, ..TubeOptions::default() }
}

/// Ажурная решётка: два полотна с рисунком, номер рисунка и высота уходят в прозрачность.
pub fn add_lattice_panel(mesh: &mut MeshBuilder, panel: LatticePanel) {
    let LatticePanel { left_x, right_x, base_y, z, height, pattern, color } = panel;
    let code = f64::from(pattern) * 64.0 + js::round(height * 20.0);
    for side in [1.0, -1.0] {
        let corners = if side > 0.0 { [left_x, right_x, right_x, left_x] } else { [right_x, left_x, left_x, right_x] };
        let quad = [0, 1, 2, 3].map(|corner| {
            let x = corners[corner];
            let y = if corner < 2 { 0.0 } else { height };
            mesh.add_vertex_with_alpha([x, base_y + y, z], [0.0, 0.0, side], LATTICE, color, [x - left_x, y], code)
        });
        mesh.add_quad(quad);
    }
}
