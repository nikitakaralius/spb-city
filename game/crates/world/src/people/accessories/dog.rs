use shared::js::{cos, sin};
use shared::math::clamp01;

use crate::people::mesh_builder::{Ends, Material, PersonMesh, SkinPoint, Slot, at, paint, ring};

const X: f64 = -0.62;
const Z: f64 = 0.42;
const HALF_LENGTH: f64 = 0.27;
const BODY_BONES: [f64; 3] = [14.0, 14.0, 0.0];
const HEAD_BONES: [f64; 3] = [15.0, 15.0, 0.0];

/// Собака на поводке рядом с человеком.
pub fn add_dog(mesh: &mut PersonMesh, is_small: bool, is_low_detail: bool) {
    let (height, girth) = if is_small { (0.21, 0.075) } else { (0.4, 0.1) };
    let fur = paint(Slot::Hat, Material::Fur);
    let gloss = paint(Slot::Dark, Material::Gloss);
    let leather = paint(Slot::Accessory, Material::Leather);
    let tube_sides = if is_low_detail { 3 } else { 6 };
    let ring_at = |(dz, y, radius_x, radius_y): (f64, f64, f64, f64)| {
        ring(if is_low_detail { 5 } else { 9 }, |angle| at(X + cos(angle) * radius_x, y + sin(angle) * radius_y, Z + dz))
    };
    let body = [
        (-HALF_LENGTH - 0.06, height + 0.01, girth * 0.4, girth * 0.45),
        (-HALF_LENGTH, height, girth * 0.85, girth * 0.9),
        (-0.05, height, girth * 0.95, girth * 0.95),
        (HALF_LENGTH * 0.6, height - 0.01, girth * 1.05, girth * 1.2),
        (HALF_LENGTH, height + 0.02, girth * 0.8, girth * 0.95),
        (HALF_LENGTH + 0.07, height + 0.06, girth * 0.55, girth * 0.65),
    ];
    mesh.skin(&body.map(ring_at), fur, BODY_BONES, Ends::CapBoth);
    let head = [
        (HALF_LENGTH + 0.02, height + 0.09, girth * 0.55, girth * 0.6),
        (HALF_LENGTH + 0.08, height + 0.17, girth * 0.6, girth * 0.65),
        (HALF_LENGTH + 0.15, height + 0.19, girth * 0.62, girth * 0.62),
        (HALF_LENGTH + 0.2, height + 0.17, girth * 0.4, girth * 0.4),
        (HALF_LENGTH + 0.29, height + 0.15, girth * 0.28, girth * 0.27),
        (HALF_LENGTH + 0.31, height + 0.15, girth * 0.12, girth * 0.12),
    ];
    mesh.skin(&head.map(ring_at), fur, HEAD_BONES, Ends::CapBoth);
    mesh.blob([X, height + 0.165, Z + HALF_LENGTH + 0.312], [0.014, 0.012, 0.01], gloss, HEAD_BONES, 5, 3);
    for side in [-1.0, 1.0] {
        let ear = [X + side * girth * 0.55, height + 0.2, Z + HALF_LENGTH + 0.12];
        mesh.blob(ear, [0.012, 0.05, 0.028], fur.shaded(0.8), HEAD_BONES, 5, 3);
        if !is_low_detail {
            let eye = [X + side * girth * 0.32, height + 0.2, Z + HALF_LENGTH + 0.2];
            mesh.blob(eye, [0.008, 0.008, 0.006], gloss, HEAD_BONES, 5, 3);
        }
        let (front_bone, back_bone) = if side > 0.0 { (16.0, 18.0) } else { (17.0, 19.0) };
        for (leg, bone) in [(HALF_LENGTH * 0.72, front_bone), (-HALF_LENGTH * 0.85, back_bone)] {
            let x = X + side * girth * 0.6;
            let path = [
                [x, height - 0.02, Z + leg, 0.036],
                [x, height * 0.5, Z + leg - if leg < 0.0 { 0.02 } else { 0.0 }, 0.022],
                [x, 0.03, Z + leg, 0.017],
                [x, 0.012, Z + leg + 0.03, 0.018],
            ];
            mesh.tube(&path, fur, [14.0, bone, 1.0], tube_sides);
        }
    }
    let tail = [
        [X, height + 0.05, Z - HALF_LENGTH - 0.04, 0.022],
        [X, height + 0.14, Z - HALF_LENGTH - 0.12, 0.026],
        [X, height + 0.24, Z - HALF_LENGTH - 0.13, 0.022],
        [X, height + 0.29, Z - HALF_LENGTH - 0.09, 0.006],
    ];
    mesh.tube(&tail, fur, BODY_BONES, tube_sides);
    let collar = [[X, height + 0.12, Z + HALF_LENGTH + 0.02, 0.052], [X, height + 0.15, Z + HALF_LENGTH + 0.04, 0.052]];
    mesh.tube(&collar, leather, HEAD_BONES, 8);
    let leash = [[X, height + 0.18, Z + HALF_LENGTH, 0.004], [X + 0.1, 0.58, Z - 0.02, 0.004], [-0.206, 0.815, 0.03, 0.004]];
    mesh.tube(&leash, leather, |point: &SkinPoint| [14.0, 21.0, clamp01((point[0] - X) / 0.36)], 3);
}
