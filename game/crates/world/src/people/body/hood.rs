use shared::js::{cos, max, pow, sin};
use shared::math::lerp;

use super::cloth::Wear;
use super::outfit::Outfit;
use super::torso_shape::{COLLAR_BONES, torso_bones};
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, Slot, paint, ring, squared_ring};

fn cloth_of(is_puffer: bool) -> Material {
    if is_puffer { Material::Puff } else { Material::Tee }
}

/// Валик капюшона вокруг шеи.
fn add_roll(mesh: &mut PersonMesh, outfit: &Outfit, is_puffer: bool) {
    let rings: Vec<Ring> = (0..13)
        .map(|i| {
            let angle = (f64::from(i) / 12.0 - 0.5) * 2.0 * 2.62;
            let (sine, cosine) = (sin(angle), cos(angle));
            let frontness = (1.0 - cosine) / 2.0;
            let radius = lerp(0.031, 0.013, pow(frontness, 1.5)) * (1.0 + 0.1 * sin(angle * 5.0 + outfit.seed));
            let x = sine * (0.098 + if is_puffer { 0.008 } else { 0.0 });
            let y = 1.507 + 0.016 * cosine - 0.03 * frontness * frontness;
            let z = -0.018 - if cosine > 0.0 { cosine * 0.092 } else { cosine * 0.088 } - if is_puffer { 0.006 } else { 0.0 };
            ring(7, |turn| {
                let radial = cos(turn) * radius;
                let vertical = sin(turn) * radius * 1.15;
                [x + sine * radial, y + vertical, z + -cosine * radial, 0.75 + 0.25 * max(0.0, sin(turn))]
            })
        })
        .collect();
    mesh.skin(&rings, paint(outfit.top_slot, cloth_of(is_puffer)), COLLAR_BONES, Ends::CapBoth);
}

/// Капюшон на спине.
fn add_sack(mesh: &mut PersonMesh, outfit: &Outfit, is_puffer: bool) {
    let thickness = outfit.person.wear.thickness();
    let rings = [
        (1.325, 0.02, 0.012, -0.142),
        (1.345, 0.062, 0.022, -0.15),
        (1.4, 0.1, 0.036, -0.146),
        (1.455, 0.112, 0.044, -0.13),
        (1.5, 0.104, 0.036, -0.112),
    ]
    .map(|(y, radius_x, radius_z, z)| {
        squared_ring(y, 0.0, z - thickness * 0.6, radius_x * (1.0 + 0.03 * sin(y * 90.0)), radius_z, 12, 2.3)
    });
    mesh.skin(&rings, paint(outfit.top_slot, cloth_of(is_puffer)), COLLAR_BONES, Ends::CapStart);
}

fn add_fur(mesh: &mut PersonMesh) {
    let path: [[f64; 4]; 13] = std::array::from_fn(|i| {
        let angle = (i as f64 / 12.0 - 0.5) * 4.4;
        [sin(angle) * 0.118, 1.525 - 0.018 * (1.0 - cos(angle)), -0.03 - cos(angle) * 0.105, 0.021]
    });
    mesh.tube(&path, paint(Slot::Accessory, Material::Fur), COLLAR_BONES, 6);
}

fn add_cords(mesh: &mut PersonMesh, outfit: &Outfit) {
    for side in [-1.0, 1.0] {
        let heights = [1.462, 1.43, 1.39, 1.345 - 0.01 * side];
        let path: [[f64; 4]; 4] = std::array::from_fn(|i| {
            let [x, y, z, _] = outfit.front_point(side * (0.03 + 0.004 * i as f64), heights[i], 0.004, 1.0);
            [x, y, z, if i == 3 { 0.0045 } else { 0.0028 }]
        });
        mesh.tube(&path, paint(Slot::Light, Material::Plain), COLLAR_BONES, 4);
    }
}

/// Откинутый капюшон.
pub fn add_hood(mesh: &mut PersonMesh, outfit: &Outfit) {
    let is_puffer = outfit.person.wear == Wear::Puff;
    add_roll(mesh, outfit, is_puffer);
    add_sack(mesh, outfit, is_puffer);
    if outfit.person.has_fur_hood {
        add_fur(mesh);
    }
    if !is_puffer {
        add_cords(mesh, outfit);
    }
}

/// Карман-кенгуру.
pub fn add_hoodie_pocket(mesh: &mut PersonMesh, outfit: &Outfit) {
    for side in [-1.0, 1.0] {
        let rings = [(1.075, 0.022, 0.06), (1.045, 0.012, 0.092), (1.0, 0.01, 0.118), (0.955, 0.01, 0.12)].map(|(y, inner, outer)| {
            vec![
                outfit.front_point(side * inner, y, 0.001, 0.7),
                outfit.front_point(side * (inner + 0.004), y, 0.0065, 1.0),
                outfit.front_point(side * outer, y, 0.0065, 1.0),
                outfit.front_point(side * (outer + 0.004), y, -0.001, 0.4),
            ]
        });
        mesh.skin(&rings, paint(outfit.top_slot, Material::Tee), torso_bones, Ends::Strip);
    }
}
