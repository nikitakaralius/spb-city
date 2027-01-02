use shared::js::{cos, min, pow};

use super::outfit::Outfit;
use super::torso_shape::COLLAR_BONES;
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, Slot, paint, ring};

/// Жилет со светоотражающими полосами.
pub fn add_vest(mesh: &mut PersonMesh, outfit: &Outfit) {
    const TOP: f64 = 1.445;
    let heights: &[f64] =
        if outfit.is_low_detail { &[0.96, 1.2, TOP] } else { &[0.96, 1.04, 1.1, 1.16, 1.22, 1.28, 1.34, 1.39, TOP, 1.475, 1.6] };
    let rings: Vec<Ring> = heights
        .iter()
        .map(|&y| {
            ring(outfit.sides, |angle| {
                let edge = outfit.collar_height(angle) - 0.01 - 0.12 * pow((1.0 + cos(angle)) / 2.0, 9.0);
                outfit.top_point(min(y, edge), angle, 0.01)
            })
        })
        .collect();
    mesh.skin(&rings, paint(Slot::Vest, Material::Tee), COLLAR_BONES, Ends::Through);
    if outfit.person.has_stripe {
        for (bottom, top) in [(1.1, 1.15), (1.24, 1.29)] {
            let rings = [bottom, (bottom + top) / 2.0, top].map(|y| ring(outfit.sides, |angle| outfit.top_point(y, angle, 0.013)));
            mesh.skin(&rings, paint(Slot::Stripe, Material::Reflective), COLLAR_BONES, Ends::Through);
        }
    }
}
