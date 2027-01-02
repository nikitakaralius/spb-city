use shared::js::{cos, max, sin};
use shared::math::{length2, lerp};

use super::{Face, HEAD_BONES, skull_point};
use crate::people::body::outfit::{Beard, BodyOptions};
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, SkinPoint, Slot, at, bump, paint, smooth_step};

const COLUMNS: usize = 17;
const LONG: [(f64, f64); 9] = [
    (1.528, 0.016),
    (1.545, 0.024),
    (1.56, 0.024),
    (1.578, 0.018),
    (1.598, 0.013),
    (1.62, 0.0095),
    (1.645, 0.0065),
    (1.668, 0.004),
    (1.69, 0.0012),
];
const SHORT: [(f64, f64); 7] =
    [(1.56, 0.004), (1.572, 0.0065), (1.59, 0.007), (1.615, 0.0055), (1.645, 0.0042), (1.668, 0.0028), (1.69, 0.0008)];

fn beard_point(y: f64, thickness: f64, column: usize, face: &Face) -> SkinPoint {
    let angle = (column as f64 / (COLUMNS - 1) as f64 - 0.5) * 2.0 * 1.36;
    let side = angle.abs();
    let [x, mut point_y, z, _] = skull_point(max(y, 1.563), angle, face);
    let radius = length2(x, z);
    let noise = sin(angle * 17.0 + y * 60.0);
    if y > 1.68 {
        point_y += 0.016 * smooth_step(1.0, 1.3, side);
    }
    let mut lift = thickness * (1.0 + 0.16 * noise);
    if y > 1.64 {
        lift = lerp(-0.008, lift, smooth_step(0.5, 0.8, side));
    }
    if y > 1.66 {
        lift -= 0.004 * (1.0 - smooth_step(0.8, 1.1, side));
    }
    lift -= 0.01 * bump(side, 0.24) * bump(y - 1.622, 0.01);
    if y < 1.563 {
        point_y = y + 0.03 * (1.0 - cos(angle)) + 0.004 * noise;
    }
    let narrow = if y < 1.55 { 0.86 } else { 1.0 };
    [x * (1.0 + lift / radius) * narrow, point_y, z * (1.0 + lift / radius), 0.8 + 0.2 * noise]
}

/// Борода или щетина на подбородке.
pub fn add_beard(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool, face: &Face) {
    let hair = paint(Slot::Hair, Material::Hair);
    if is_low_detail {
        mesh.blob([0.0, 1.6, 0.05], [0.05, 0.045, 0.05], hair, HEAD_BONES, 7, 3);
        return;
    }
    let rows: &[(f64, f64)] = if person.beard == Beard::Long { &LONG } else { &SHORT };
    let rings: Vec<Ring> = rows
        .iter()
        .map(|&(y, thickness)| {
            let mut ring: Ring = (0..COLUMNS).map(|column| beard_point(y, thickness, column, face)).collect();
            for column in (1..COLUMNS - 1).rev() {
                let [x, y, z, _] = ring[column];
                ring.push(at(x * 0.8, y, z * 0.8));
            }
            ring
        })
        .collect();
    mesh.skin(&rings, hair, HEAD_BONES, Ends::CapStart);
    add_mustache(mesh);
}

pub fn add_mustache(mesh: &mut PersonMesh) {
    for side in [-1.0, 1.0] {
        let path = [
            [0.0, 1.6435, 0.0955, 0.0036],
            [side * 0.011, 1.6425, 0.0945, 0.0054],
            [side * 0.022, 1.6385, 0.0885, 0.0046],
            [side * 0.031, 1.632, 0.0815, 0.0012],
        ];
        mesh.tube(&path, paint(Slot::Hair, Material::Hair), HEAD_BONES, 5);
    }
}
