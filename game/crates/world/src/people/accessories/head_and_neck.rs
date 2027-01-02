use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::TORSO_BONES;
use crate::people::body::outfit::{BodyOptions, Scarf};
use crate::people::head::HEAD_BONES;
use crate::people::mesh_builder::{
    Ends, Material, PersonMesh, Ring, SkinPoint, Slot, at, paint, ring, round_ring, smooth_step, squared_ring,
};

/// Очки: простые или тёмные.
pub fn add_glasses(mesh: &mut PersonMesh, is_dark: bool, is_low_detail: bool) {
    let gloss = paint(Slot::Dark, Material::Gloss);
    for side in [-1.0, 1.0] {
        let rim = |radius: f64, dz: f64| {
            ring(if is_low_detail { 6 } else { 12 }, |angle| {
                let (sine, cosine) = (sin(angle), cos(angle));
                at(side * 0.0315 + cosine * radius * 1.12, 1.6965 + sine * radius, 0.099 - 0.004 * cosine * side * cosine + dz)
            })
        };
        let frame = [rim(0.0165, -0.0015), rim(0.019, -0.0015), rim(0.019, 0.002), rim(0.0165, 0.002)];
        mesh.skin(&frame, gloss, HEAD_BONES, Ends::Through);
        if is_dark {
            mesh.skin(&[rim(0.0165, 0.0), rim(0.004, 0.001)], paint(Slot::Dark, Material::Lens), HEAD_BONES, Ends::CapEnd);
        }
        let temple = [[side * 0.051, 1.7, 0.096, 0.002], [side * 0.074, 1.7, 0.07, 0.0022], [side * 0.079, 1.699, -0.01, 0.0022]];
        mesh.tube(&temple, gloss, HEAD_BONES, 3);
    }
    mesh.tube(&[[-0.012, 1.7, 0.1005, 0.0018], [0.012, 1.7, 0.1005, 0.0018]], gloss, HEAD_BONES, 3);
}

/// Шарф.
pub fn add_scarf(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool) {
    let knit = paint(Slot::Accessory, Material::Knit);
    let rings = [
        (1.478, 0.105, 0.098, -0.004),
        (1.5, 0.112, 0.108, 0.0),
        (1.525, 0.104, 0.104, 0.004),
        (1.552, 0.094, 0.099, 0.008),
        (1.572, 0.08, 0.088, 0.008),
        (1.565, 0.066, 0.07, 0.006),
    ]
    .map(|(y, radius_x, radius_z, z)| round_ring(y, 0.0, z, radius_x, radius_z, if is_low_detail { 6 } else { 14 }));
    let bones = |point: &SkinPoint| [1.0, 2.0, smooth_step(1.5, 1.6, point[1]) * 0.5];
    mesh.skin(&rings, knit.shaded(0.9), bones, Ends::Through);
    if person.scarf == Scarf::Tucked {
        return;
    }
    let shift = if person.wear.thickness() > 0.03 { 0.02 } else { 0.0 };
    let rings = [
        (1.51, 0.045, 0.02, 0.11),
        (1.4, 0.05, 0.017, 0.155),
        (1.28, 0.052, 0.014, 0.17),
        (1.17, 0.054, 0.013, 0.166),
        (1.14, 0.054, 0.012, 0.16),
    ]
    .map(|(y, radius_x, radius_z, z)| squared_ring(y, 0.045, z + shift, radius_x, radius_z, if is_low_detail { 4 } else { 8 }, 3.0));
    mesh.skin(&rings, knit, TORSO_BONES, Ends::CapBoth);
}

/// Наушники.
pub fn add_headphones(mesh: &mut PersonMesh, is_low_detail: bool) {
    let gloss = paint(Slot::Accessory, Material::Gloss);
    let nodes = if is_low_detail { 6 } else { 11 };
    let band: Vec<[f64; 4]> = (0..nodes)
        .map(|i| {
            let angle = (f64::from(i) / f64::from(nodes - 1) - 0.5) * PI * 1.04;
            [sin(angle) * 0.091, 1.7 + cos(angle) * 0.148, -0.004, 0.0065]
        })
        .collect();
    mesh.tube(&band, gloss, HEAD_BONES, 4);
    for side in [-1.0, 1.0] {
        let rings: [Ring; 4] = [(0.068, 0.03), (0.076, 0.036), (0.096, 0.036), (0.102, 0.026)].map(|(x, radius)| {
            ring(if is_low_detail { 6 } else { 10 }, |angle| at(side * x, 1.692 + cos(angle) * radius, -0.006 + sin(angle) * radius * 0.85))
        });
        mesh.skin(&rings, gloss, HEAD_BONES, Ends::CapEnd);
    }
}
