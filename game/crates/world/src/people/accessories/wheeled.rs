use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::ROLLING_BONES;
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, Slot, at, paint, squared_ring};

/// Сумка на колёсах.
pub fn add_cart(mesh: &mut PersonMesh, is_low_detail: bool) {
    let segments = if is_low_detail { 6 } else { 12 };
    let rubber = paint(Slot::Dark, Material::Rubber);
    let rings = [(0.16, 0.15, 0.1), (0.18, 0.17, 0.12), (0.55, 0.18, 0.125), (0.62, 0.16, 0.11), (0.645, 0.1, 0.06)]
        .map(|(y, radius_x, radius_z)| squared_ring(y, 0.22, -0.47 + (y - 0.16) * 0.12, radius_x, radius_z, segments, 3.4));
    mesh.skin(&rings, paint(Slot::Accessory, Material::Plaid), ROLLING_BONES, Ends::CapBoth);
    for side in [-1.0, 1.0] {
        mesh.wheel([0.22 + side * 0.19, 0.085, -0.47 - 0.06], 0.085, 0.028, rubber, ROLLING_BONES, segments);
        if !is_low_detail {
            let frame = [
                [0.22 + side * 0.13, 0.12, -0.47 - 0.13, 0.009],
                [0.22 + side * 0.12, 0.74, -0.47 - 0.05, 0.009],
                [0.22 + side * 0.06, 0.885, -0.47 + 0.31, 0.009],
            ];
            mesh.tube(&frame, paint(Slot::Light, Material::Gloss), ROLLING_BONES, 4);
        }
    }
    let handle = [[0.22 - 0.08, 0.885, -0.47 + 0.32, 0.011], [0.22 + 0.08, 0.885, -0.47 + 0.32, 0.011]];
    mesh.tube(&handle, rubber, ROLLING_BONES, 4);
}

/// Козырёк коляски.
fn add_pram_hood(mesh: &mut PersonMesh, is_low_detail: bool) {
    let (rows, columns) = if is_low_detail { (2, 5) } else { (5, 9) };
    let rings: Vec<Ring> = (0..=rows)
        .map(|i| {
            let tilt = f64::from(i) / f64::from(rows) * 1.5;
            let mut ring: Ring = (0..columns)
                .map(|j| {
                    let angle = (j as f64 / (columns - 1) as f64 - 0.5) * PI;
                    at(sin(angle) * 0.207, 0.7 + cos(angle) * 0.27 * cos(tilt * 0.5 + 0.1), 0.93 + 0.1 + tilt * 0.2 * cos(angle) + 0.02)
                })
                .collect();
            for j in (1..columns - 1).rev() {
                let [x, y, z, _] = ring[j];
                ring.push(at(x * 0.93, y - 0.012, z));
            }
            ring
        })
        .collect();
    mesh.skin(&rings, paint(Slot::Accessory, Material::Tee), ROLLING_BONES, Ends::CapEnd);
}

/// Коляска.
pub fn add_pram(mesh: &mut PersonMesh, is_low_detail: bool) {
    const Z: f64 = 0.93;
    let sides = if is_low_detail { 6 } else { 12 };
    let rubber = paint(Slot::Dark, Material::Rubber);
    let steel = paint(Slot::Light, Material::Gloss);
    let basket = [(0.44, 0.12, 0.27), (0.47, 0.17, 0.34), (0.62, 0.2, 0.38), (0.7, 0.205, 0.39)]
        .map(|(y, radius_x, radius_z)| squared_ring(y, 0.0, Z, radius_x, radius_z, sides, 3.0));
    mesh.skin(&basket, paint(Slot::Accessory, Material::Tee), ROLLING_BONES, Ends::CapStart);
    let blanket = [(0.7, 0.2, 0.36), (0.71, 0.19, 0.35), (0.735, 0.12, 0.26)]
        .map(|(y, radius_x, radius_z)| squared_ring(y, 0.0, Z, radius_x, radius_z, sides, 3.0));
    mesh.skin(&blanket, paint(Slot::Light, Material::Knit), ROLLING_BONES, Ends::CapEnd);
    add_pram_hood(mesh, is_low_detail);
    for side in [-1.0, 1.0] {
        for z in [-0.27, 0.27] {
            mesh.wheel([side * 0.21, 0.115, Z + z], 0.115, 0.035, rubber, ROLLING_BONES, sides);
        }
        if !is_low_detail {
            let back = [[side * 0.19, 0.14, Z + 0.27, 0.01], [side * 0.17, 0.46, Z - 0.1, 0.01], [side * 0.17, 1.0, Z - 0.55, 0.011]];
            mesh.tube(&back, steel, ROLLING_BONES, 4);
            mesh.tube(&[[side * 0.19, 0.14, Z - 0.27, 0.01], [side * 0.17, 0.46, Z + 0.1, 0.01]], steel, ROLLING_BONES, 4);
        }
    }
    mesh.tube(&[[-0.17, 1.0, Z - 0.55, 0.014], [0.17, 1.0, Z - 0.55, 0.014]], rubber, ROLLING_BONES, 5);
}
