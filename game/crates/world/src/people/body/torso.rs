use shared::js::round;
use shared::math::lerp;

use super::cloth::Wear;
use super::outfit::Outfit;
use super::torso_shape::torso_bones;
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, Slot, paint, ring, smooth_step};

/// Верх одежды от подола до ворота.
fn add_top(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (wear, is_low_detail, is_tucked) = (outfit.person.wear, outfit.is_low_detail, outfit.person.is_tucked);
    let bottom = if wear == Wear::Skin {
        1.0
    } else if is_tucked {
        0.93
    } else {
        outfit.rib_top
    };
    let mut heights = Vec::new();
    if is_low_detail {
        heights.push(bottom);
        if bottom < 0.5 {
            heights.extend([0.65, 0.88]);
        } else if bottom < 0.7 {
            heights.push(0.88);
        }
        heights.extend([1.05, 1.2, 1.32, 1.42]);
    } else if wear == Wear::Puff {
        let mut y = bottom;
        while y < 1.44 {
            heights.push(y);
            y += 0.0425;
        }
    } else {
        let mut y = bottom;
        while y < 0.88 {
            heights.push(y);
            y += 0.075;
        }
        let steps = round((1.425 - y) / 0.05);
        heights.extend((0..=steps as usize).map(|i| lerp(y, 1.425, i as f64 / steps)));
    }
    let mut rings: Vec<Ring> =
        heights.iter().map(|&y| outfit.fit_skin(ring(outfit.sides, |angle| outfit.top_point(y, angle, 0.0)))).collect();
    let top = heights[heights.len() - 1];
    for &t in if is_low_detail { &[0.6, 1.0][..] } else { &[0.35, 0.7, 1.0] } {
        rings.push(ring(outfit.sides, |angle| outfit.top_point(lerp(top, outfit.collar_height(angle), t), angle, 0.0)));
    }
    if !is_low_detail && !is_tucked && wear != Wear::Skin {
        let inside = rings[0].iter().map(|point| [point[0] * 0.9, point[1] + 0.03, point[2] * 0.9, 0.45]).collect();
        rings.insert(0, inside);
    }
    mesh.skin(&rings, paint(outfit.top_slot, wear.material()), torso_bones, Ends::Through);
}

/// Резинка по низу.
fn add_rib_hem(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (thickness, drape) = (outfit.person.wear.thickness(), outfit.person.wear.drape());
    let (hem, rib_top) = (outfit.hem, outfit.rib_top);
    let rows = if outfit.is_low_detail {
        vec![(hem, thickness * 0.75), (rib_top + 0.01, thickness * 0.75)]
    } else {
        vec![
            (hem, thickness * 0.2),
            (hem + 0.003, thickness * 0.75),
            (hem + 0.025, thickness * 0.9),
            (rib_top + 0.006, thickness * 0.95),
            (rib_top + 0.012, thickness * 0.5),
        ]
    };
    let rings: Vec<Ring> = rows.into_iter().map(|(y, offset)| outfit.torso_ring(y, offset, drape)).collect();
    mesh.skin(&rings, paint(outfit.top_slot, Material::Rib).shaded(0.9), torso_bones, Ends::Through);
}

fn add_hips(mesh: &mut PersonMesh, outfit: &Outfit) {
    let person = outfit.person;
    let is_skin = person.wear == Wear::Skin;
    let heights: &[f64] = match (outfit.is_low_detail, is_skin) {
        (true, true) => &[0.8, 0.93, 1.04],
        (true, false) => &[0.84, 0.95],
        (false, _) if person.is_tucked || is_skin => &[0.79, 0.83, 0.87, 0.91, 0.95, 0.99, 1.035],
        (false, _) => &[0.79, 0.83, 0.87, 0.91, 0.95],
    };
    let rings: Vec<Ring> = heights
        .iter()
        .map(|&y| {
            let offset = if y < 0.8 {
                -0.004
            } else if is_skin {
                0.013 * smooth_step(1.05, 1.0, y)
            } else if person.is_tucked {
                0.006
            } else {
                -0.003
            };
            outfit.fit_skin(outfit.torso_ring(y, offset, if is_skin { person.wear.drape() } else { 0.0 }))
        })
        .collect();
    mesh.skin_shaded(&rings, outfit.pants_paint(), [0.0, 0.0, 0.0], Ends::Through, |point| {
        1.0 - 0.45 * smooth_step(0.09, 0.0, point[0].abs()) * smooth_step(0.86, 0.79, point[1])
    });
}

/// Туловище: верх, резинка по низу и таз.
pub fn add_torso(mesh: &mut PersonMesh, outfit: &Outfit) {
    add_top(mesh, outfit);
    if outfit.has_rib_hem {
        add_rib_hem(mesh, outfit);
    }
    if !outfit.has_skirt() {
        add_hips(mesh, outfit);
    }
}

impl Outfit<'_> {
    pub fn pants_paint(&self) -> crate::people::mesh_builder::Paint {
        if self.person.has_skin_pants {
            paint(Slot::Skin, Material::Skin)
        } else {
            paint(Slot::Pants, self.person.pants_material.unwrap_or(Material::Denim))
        }
    }
}
