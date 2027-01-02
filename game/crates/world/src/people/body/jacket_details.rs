use shared::js::{max, min};
use shared::math::lerp;

use super::cloth::Wear;
use super::outfit::Outfit;
use super::torso_shape::{COLLAR_BONES, torso_bones};
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, Slot, paint, ring, smooth_step};

/// Лацканы пиджака и пальто.
pub fn add_lapels(mesh: &mut PersonMesh, outfit: &Outfit) {
    let is_suit = outfit.person.wear == Wear::Suit;
    let bottom = if is_suit { 1.13 } else { 1.24 };
    let slope = if is_suit { 0.25 } else { 0.28 };
    let scale = if is_suit { 1.0 } else { 1.35 };
    for side in [-1.0, 1.0] {
        let rings: [Ring; 8] = std::array::from_fn(|row| {
            let y = lerp(bottom - 0.012, 1.482, row as f64 / 7.0);
            let x = max(0.0, min((y - bottom) * slope, 0.052 - 0.25 * max(0.0, y - 1.42)));
            let width = scale
                * if y < 1.41 {
                    lerp(0.006, 0.05, smooth_step(bottom - 0.01, 1.4, y))
                } else {
                    lerp(0.034, 0.04, smooth_step(1.41, 1.48, y))
                };
            vec![
                outfit.front_point(side * (x - 0.001), y, 0.001, 0.8),
                outfit.front_point(side * (x + width * 0.45), y, 0.0085, 1.0),
                outfit.front_point(side * (x + width), y, 0.0065, 1.0),
                outfit.front_point(side * (x + width + 0.002), y - 0.002, -0.001, 0.35),
            ]
        });
        mesh.skin(&rings, paint(outfit.top_slot, Material::Plain), COLLAR_BONES, Ends::Strip);
    }
}

/// Пояс пальто с пряжкой.
pub fn add_sash(mesh: &mut PersonMesh, outfit: &Outfit) {
    let rings = [(1.028, 0.004), (1.032, 0.011), (1.068, 0.011), (1.072, 0.004)]
        .map(|(y, offset)| ring(outfit.sides, |angle| outfit.top_point(y, angle, offset)));
    mesh.skin(&rings, paint(outfit.top_slot, Material::Plain).shaded(0.92), COLLAR_BONES, Ends::Through);
    let z = outfit.front_point(0.0, 1.05, 0.014, 1.0)[2];
    mesh.block([0.0, 1.028, z], [0.05, 0.044, 0.008], paint(Slot::Dark, Material::Gloss), COLLAR_BONES);
}

/// Клапаны карманов.
pub fn add_pocket_flaps(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (y, height) = if outfit.has_coat() { (0.9, 0.05) } else { (0.915, 0.034) };
    for side in [-1.0, 1.0] {
        let rings = [(y + 0.004, 0.001, 0.5), (y, 0.008, 1.0), (y - height, 0.009, 1.0), (y - height - 0.003, 0.0, 0.35)].map(
            |(y, offset, shade)| {
                [-1.0, 0.0, 1.0].map(|k| outfit.front_point(side * (0.098 + k * 0.036), y + k * 0.004, offset, shade)).to_vec()
            },
        );
        mesh.skin(&rings, paint(outfit.top_slot, Material::Plain), torso_bones, Ends::Strip);
    }
}
