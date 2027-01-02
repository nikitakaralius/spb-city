use shared::js::{max, min, sin};
use shared::math::lerp;

use super::outfit::{Outfit, Skirt};
use super::torso_shape::{COLLAR_BONES, torso_bones, torso_point};
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, SkinPoint, Slot, bump, paint, ring, smooth_step};

impl Outfit<'_> {
    fn skirt_slot(&self) -> Slot {
        if self.person.has_skirt_color { Slot::Belt } else { Slot::Top }
    }
}

/// Юбка со складками.
pub fn add_skirt(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (person, is_low_detail, seed) = (outfit.person, outfit.is_low_detail, outfit.seed);
    let is_long = person.skirt == Skirt::Long;
    let bottom = if is_long { 0.33 } else { 0.5 };
    let flare = person.skirt_flare.unwrap_or(0.13) / 0.17;
    let folds = if person.is_tucked { 6.0 } else { 5.0 };
    let heights = if outfit.has_coat() && outfit.hem - bottom > 0.02 {
        vec![bottom, outfit.hem + 0.04]
    } else if is_low_detail {
        vec![bottom, 0.7, 0.9, 1.03]
    } else {
        let between = |t| lerp(bottom, 0.86, t);
        vec![bottom, bottom + 0.004, between(0.25), between(0.5), between(0.75), 0.86, 0.91, 0.96, 1.005, 1.045]
    };
    let rings: Vec<Ring> = heights
        .iter()
        .enumerate()
        .map(|(row, &y)| {
            let drop = max(0.0, 0.9 - y);
            ring(outfit.sides, |angle| {
                let waist = if person.is_tucked { 0.006 * bump(y - 0.99, 0.03) } else { 0.0 };
                let mut point = torso_point(person, y, angle, 0.008 + waist, 0.0);
                let fold = if is_low_detail {
                    0.0
                } else {
                    (0.15 * sin(angle * folds + seed + y * 1.5) + 0.08 * sin(angle * 3.0 - seed)) * smooth_step(0.0, 0.4, drop)
                };
                let widening = 1.0 + drop * flare * 0.85 * (1.0 + fold * 1.6) + fold * 0.22;
                point[0] *= widening;
                point[2] *= widening;
                point[3] = 1.0 + min(0.0, fold) * 1.6 - if row == 0 && !is_low_detail { 0.4 } else { 0.0 };
                point
            })
        })
        .collect();
    let bones = |point: &SkinPoint| {
        if point[1] > 0.97 {
            return torso_bones(point);
        }
        let share = if is_long { 0.9 } else { 0.72 };
        let thigh = if point[0] > 0.0 { 7.0 } else { 9.0 };
        [0.0, thigh, share * smooth_step(0.95, 0.62, point[1]) * smooth_step(0.0, 0.055, point[0].abs())]
    };
    mesh.skin(&rings, paint(outfit.skirt_slot(), person.skirt_material.unwrap_or(Material::Silk)), bones, Ends::Through);
}

/// Пояс юбки поверх заправленного верха.
pub fn add_waistband(mesh: &mut PersonMesh, outfit: &Outfit) {
    let rings = [(1.022, 0.002), (1.026, 0.01), (1.052, 0.01), (1.056, 0.002)].map(|(y, offset)| outfit.torso_ring(y, offset + 0.006, 0.1));
    mesh.skin(&rings, paint(outfit.skirt_slot(), Material::Plain).shaded(0.8), COLLAR_BONES, Ends::Through);
}

/// Ремень брюк.
pub fn add_belt(mesh: &mut PersonMesh, outfit: &Outfit) {
    let wear = outfit.person.wear;
    let rings = [1.0, 1.045].map(|y| outfit.torso_ring(y, wear.thickness() + 0.009, wear.drape()));
    mesh.skin(&rings, paint(Slot::Belt, Material::Leather), COLLAR_BONES, Ends::Through);
}
