use std::f64::consts::{FRAC_1_SQRT_2, PI};

use shared::js::{cos, pow, sign, sin};

use super::RIGHT_HAND_BONES;
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, Slot, at, paint, ring_angle};

/// Телефон в руке.
pub fn add_phone(mesh: &mut PersonMesh, is_low_detail: bool) {
    const X: f64 = -0.2015;
    let points = if is_low_detail { 4 } else { 16 };
    let ring = |(x, half_length, half_width): (f64, f64, f64)| -> Ring {
        (0..points)
            .map(|i| {
                let angle = (i as f64 + 0.5) / points as f64 * 2.0 * PI;
                let (sine, cosine) = (sin(angle), cos(angle));
                let along = sign(cosine) * pow(cosine.abs(), 0.22) * half_length;
                let across = sign(sine) * pow(sine.abs(), 0.22) * half_width;
                at(x, 0.812 + (across - along) * FRAC_1_SQRT_2, 0.024 + (along + across) * FRAC_1_SQRT_2)
            })
            .collect()
    };
    let case: Vec<Ring> = if is_low_detail {
        [(X - 0.005, 0.092, 0.046), (X + 0.005, 0.092, 0.046)].map(ring).to_vec()
    } else {
        [(X - 0.0045, 0.074, 0.0345), (X - 0.0035, 0.0765, 0.037), (X + 0.0035, 0.0765, 0.037), (X + 0.0045, 0.075, 0.0355)]
            .map(ring)
            .to_vec()
    };
    mesh.skin(&case, paint(Slot::Dark, Material::Plain), RIGHT_HAND_BONES, Ends::CapBoth);
    let screen = [(X + 0.0046, 0.0725, 0.033), (X + 0.0052, 0.072, 0.0325)].map(ring);
    mesh.skin(&screen, paint(Slot::Light, Material::Screen), RIGHT_HAND_BONES, Ends::CapEnd);
}

/// Раскрытый зонт.
pub fn add_umbrella(mesh: &mut PersonMesh, is_low_detail: bool) {
    let handle = [
        [-0.206, 0.815 + 0.028, -0.105, 0.01],
        [-0.206, 0.815 + 0.01, -0.122, 0.011],
        [-0.206, 0.815, -0.1, 0.0115],
        [-0.206, 0.815, 0.075, 0.0115],
        [-0.206, 0.815, 0.09, 0.006],
        [-0.206, 0.815, 1.05, 0.005],
    ];
    mesh.tube(&handle, paint(Slot::Dark, Material::Gloss), RIGHT_HAND_BONES, if is_low_detail { 4 } else { 6 });
    let sides = if is_low_detail { 8 } else { 16 };
    let canopy = [(0.55, 0.8), (0.5, 0.885), (0.36, 0.965), (0.18, 1.005), (0.02, 1.02)].map(|(radius, z)| -> Ring {
        (0..sides)
            .map(|j| {
                let angle = ring_angle(j, sides);
                let is_spoke = j % 2 == 1;
                let radius = radius * if is_low_detail || is_spoke { 1.0 } else { 0.975 };
                let z = z - if is_spoke && !is_low_detail { 0.0 } else { 0.012 };
                at(-0.206 + cos(angle) * radius, 0.815 + sin(angle) * radius, 0.02 + z)
            })
            .collect()
    });
    mesh.skin(&canopy, paint(Slot::Hat, Material::Umbrella), RIGHT_HAND_BONES, Ends::Through);
}

/// Трость.
pub fn add_stick(mesh: &mut PersonMesh, is_low_detail: bool) {
    let path = [
        [-0.206, 0.808, -0.052, 0.01],
        [-0.206, 0.816, -0.03, 0.0115],
        [-0.206, 0.816, 0.05, 0.0115],
        [-0.206, 0.8, 0.074, 0.011],
        [-0.206, 0.77, 0.082, 0.0095],
        [-0.206, 0.02, 0.085, 0.009],
    ];
    mesh.tube(&path, paint(Slot::Accessory, Material::Leather), RIGHT_HAND_BONES, if is_low_detail { 3 } else { 6 });
}

/// Удочка с катушкой.
pub fn add_fishing_rod(mesh: &mut PersonMesh) {
    let path = [[-0.206, 0.815, -0.25, 0.012], [-0.206, 0.815, 0.25, 0.011], [-0.206, 0.885, 1.6, 0.006], [-0.206, 0.965, 3.2, 0.0025]];
    mesh.tube(&path, paint(Slot::Dark, Material::Gloss), RIGHT_HAND_BONES, 4);
    mesh.wheel([-0.206, 0.775, 0.12], 0.03, 0.03, paint(Slot::Light, Material::Gloss), RIGHT_HAND_BONES, 8);
}
