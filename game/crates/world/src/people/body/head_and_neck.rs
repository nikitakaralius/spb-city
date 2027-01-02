use super::cloth::Wear;
use super::outfit::Outfit;
use super::torso_shape::torso_point;
use crate::people::head::{self, HEAD_BONES};
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, SkinPoint, Slot, paint, ring, smooth_step};

fn add_head(mesh: &mut PersonMesh, outfit: &Outfit) {
    let face = &outfit.face;
    let sides = if outfit.is_low_detail { 9 } else { 24 };
    let heights = if outfit.is_low_detail { &head::COARSE_RING_HEIGHTS[..] } else { &head::RING_HEIGHTS };
    let rings: Vec<Ring> =
        heights.iter().map(|&y| (0..sides).map(|j| head::surface_point(y, head::head_angle(j, sides), face)).collect()).collect();
    let material = if outfit.person.is_old {
        Material::OldFace
    } else if outfit.person.is_kid {
        Material::KidFace
    } else {
        Material::Face
    };
    mesh.skin_shaded(&rings, paint(Slot::Skin, material), HEAD_BONES, Ends::CapBoth, head::occlusion);
}

fn add_neck(mesh: &mut PersonMesh, outfit: &Outfit) {
    let is_open = matches!(outfit.person.wear, Wear::Tee | Wear::Shirt | Wear::Knit | Wear::Skin | Wear::Plaid);
    let heights: &[f64] = if outfit.is_low_detail {
        &[1.44, 1.52, 1.61]
    } else if is_open {
        &[1.405, 1.435, 1.455, 1.468, 1.482, 1.5, 1.525, 1.56, 1.615]
    } else {
        &[1.47, 1.5, 1.54, 1.575, 1.615]
    };
    let sides = if outfit.is_low_detail { 6 } else { 16 };
    let rings: Vec<Ring> = heights.iter().map(|&y| ring(sides, |angle| torso_point(outfit.person, y, angle, -0.0015, 0.0))).collect();
    let bones = |point: &SkinPoint| [1.0, 2.0, smooth_step(1.47, 1.58, point[1])];
    mesh.skin_shaded(&rings, paint(Slot::Skin, Material::Skin), bones, Ends::Through, |point| {
        1.0 - 0.45 * smooth_step(1.5, 1.57, point[1]) * smooth_step(-0.06, 0.05, point[2])
    });
}

fn add_ears(mesh: &mut PersonMesh, outfit: &Outfit) {
    let skin = paint(Slot::Skin, Material::Skin);
    for side in [-1.0, 1.0] {
        let x = side * 0.0755 * outfit.face.width;
        mesh.blob([x, 1.688, -0.012], [0.0085, 0.0315, 0.0165], skin.shaded(0.9), HEAD_BONES, 7, 5);
        mesh.blob([x + side * 0.0062, 1.694, -0.008], [0.0045, 0.019, 0.0092], skin.shaded(0.42), HEAD_BONES, 5, 2);
    }
}

/// Голова, шея и уши.
pub fn add_head_and_neck(mesh: &mut PersonMesh, outfit: &Outfit) {
    add_head(mesh, outfit);
    add_neck(mesh, outfit);
    if !outfit.is_low_detail {
        add_ears(mesh, outfit);
    }
}
