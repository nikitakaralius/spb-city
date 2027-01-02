use shared::math::clamp01;

use super::accessories::{Thing, add_accessories};
use super::body::outfit::BodyOptions;
use super::body::torso_shape::torso_bones;
use super::head::HEAD_BONES;
use super::mesh_builder::{Ends, Material, Paint, PersonMesh, SkinPoint, Slot, paint, round_ring, smooth_step};

const CHEST: [f64; 3] = [1.0, 1.0, 0.0];
const SKIN: Paint = paint(Slot::Skin, Material::Skin);

fn add_limbs(mesh: &mut PersonMesh, side: f64) {
    let (upper_arm, foot) = if side > 0.0 { (3.0, 11.0) } else { (5.0, 12.0) };
    let arm_bones = |&[_, y, _, _]: &SkinPoint| {
        if y > 1.23 { [1.0, upper_arm, clamp01(1.0 - (y - 1.4) / 0.085)] } else { [upper_arm, upper_arm + 1.0, smooth_step(1.21, 1.09, y)] }
    };
    let arm = [
        [side * 0.14, 1.4, -0.006, 0.03],
        [side * 0.181, 1.38, -0.004, 0.048],
        [side * 0.216, 1.15, -0.002, 0.05],
        [side * 0.231, 0.92, 0.004, 0.04],
    ];
    mesh.tube(&arm, paint(Slot::Top, Material::Plain), arm_bones, 4);
    let hand = [[side * 0.232, 0.89, 0.0, 0.03], [side * 0.234, 0.74, 0.01, 0.03]];
    mesh.tube(&hand, SKIN, [upper_arm + 1.0, upper_arm + 1.0, 0.0], 3);
    let leg = [
        round_ring(0.94, side * 0.076, 0.0, 0.082, 0.1, 5),
        round_ring(0.5, side * 0.095, 0.0, 0.066, 0.074, 5),
        round_ring(0.07, side * 0.097, -0.01, 0.05, 0.06, 5),
    ];
    mesh.skin(&leg, paint(Slot::Pants, Material::Plain), super::body::legs::leg_bones(side), Ends::Through);
    mesh.block([side * 0.098, 0.0, 0.04], [0.075, 0.075, 0.25], paint(Slot::Shoes, Material::Plain), [foot, foot, 0.0]);
}

fn add_far_things(mesh: &mut PersonMesh) {
    let plain = |slot| paint(slot, Material::Plain);
    let things = plain(Slot::Accessory);
    mesh.part = Thing::Coat as u8;
    let coat = [round_ring(0.6, 0.0, 0.0, 0.215, 0.18, 6), round_ring(0.98, 0.0, 0.0, 0.18, 0.135, 6)];
    mesh.skin(&coat, plain(Slot::Top), torso_bones, Ends::Through);
    mesh.part = Thing::LongHair as u8;
    let hair = [round_ring(1.4, 0.0, -0.065, 0.1, 0.045, 5), round_ring(1.72, 0.0, -0.03, 0.085, 0.075, 5)];
    mesh.skin(&hair, paint(Slot::Hair, Material::Hair), HEAD_BONES, Ends::CapStart);
    mesh.part = Thing::Hat as u8;
    mesh.blob([0.0, 1.772, 0.0], [0.095, 0.082, 0.112], plain(Slot::Hat), HEAD_BONES, 5, 2);
    mesh.part = Thing::Backpack as u8;
    mesh.block([0.0, 1.02, -0.2], [0.28, 0.4, 0.15], things, CHEST);
    mesh.part = Thing::DeliveryBox as u8;
    mesh.block([0.0, 1.02, -0.36], [0.42, 0.45, 0.38], things, CHEST);
    mesh.part = Thing::Scarf as u8;
    mesh.tube(&[[0.0, 1.475, 0.004, 0.108], [0.0, 1.56, 0.008, 0.082]], things.shaded(0.9), CHEST, 5);
    mesh.block([0.03, 1.08, 0.135], [0.1, 0.38, 0.03], things, CHEST);
    mesh.part = Thing::Bag as u8;
    mesh.block([-0.26, 0.8, 0.0], [0.09, 0.24, 0.25], things, [0.0, 1.0, 0.0]);
    let rolling = [13.0, 13.0, 0.0];
    mesh.part = Thing::Pram as u8;
    mesh.block([0.0, 0.44, 0.93], [0.38, 0.32, 0.7], things, rolling);
    mesh.block([0.0, 0.72, 0.78], [0.38, 0.26, 0.34], things, rolling);
    mesh.part = Thing::Cart as u8;
    mesh.block([0.22, 0.14, -0.44], [0.3, 0.46, 0.21], paint(Slot::Accessory, Material::Plaid), rolling);
    let (fur, dog) = (paint(Slot::Hat, Material::Fur), [14.0, 14.0, 0.0]);
    mesh.part = Thing::Dog as u8;
    mesh.block([-0.62, 0.31, 0.42], [0.16, 0.17, 0.56], fur, dog);
    mesh.block([-0.62, 0.48, 0.76], [0.11, 0.12, 0.22], fur, [15.0, 15.0, 0.0]);
    for leg in [0.23, -0.23] {
        mesh.block([-0.62, 0.0, 0.42 + leg], [0.1, 0.32, 0.045], fur, dog);
    }
    mesh.part = 0;
}

/// Грубая сетка человека для дальних расстояний со всеми вещами.
pub fn build_far_person() -> PersonMesh {
    let mut mesh = PersonMesh::default();
    let torso = [
        round_ring(0.8, 0.0, 0.0, 0.172, 0.125, 6),
        round_ring(1.06, 0.0, 0.004, 0.158, 0.118, 6),
        round_ring(1.34, 0.0, 0.002, 0.188, 0.132, 6),
        round_ring(1.475, 0.0, -0.012, 0.125, 0.078, 6),
    ];
    mesh.skin(&torso, paint(Slot::Top, Material::Plain), torso_bones, Ends::CapEnd);
    mesh.tube(&[[0.0, 1.46, -0.012, 0.056], [0.0, 1.6, 0.002, 0.05]], SKIN.shaded(0.7), CHEST, 4);
    mesh.blob([0.0, 1.697, 0.006], [0.081, 0.118, 0.095], SKIN, HEAD_BONES, 6, 4);
    mesh.blob([0.0, 1.755, -0.024], [0.094, 0.098, 0.108], paint(Slot::Hair, Material::Hair), HEAD_BONES, 6, 3);
    for side in [1.0, -1.0] {
        add_limbs(&mut mesh, side);
    }
    add_far_things(&mut mesh);
    mesh.dry = Some(mesh.indices.len());
    add_accessories(&mut mesh, &BodyOptions { is_for_crowd: true, has_umbrella: true, ..BodyOptions::default() }, true);
    mesh
}
