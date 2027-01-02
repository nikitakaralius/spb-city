use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, or, sin};
use shared::math::length2;

use crate::tiles::TileMeshBuilder;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DomeShape {
    Round,
    Onion,
    Cone,
}

impl DomeShape {
    /// Доля радиуса и доля высоты на каждом уровне.
    fn profile(self) -> Vec<[f64; 2]> {
        match self {
            Self::Round => (0..9).map(|step| f64::from(step) * PI / 16.0).map(|turn| [or(cos(turn), 0.001), sin(turn)]).collect(),
            Self::Cone => vec![[1.0, 0.0], [0.01, 1.0]],
            Self::Onion => vec![
                [1.0, 0.0],
                [1.12, 0.08],
                [1.2, 0.18],
                [1.2, 0.28],
                [1.08, 0.4],
                [0.85, 0.52],
                [0.55, 0.64],
                [0.3, 0.76],
                [0.13, 0.88],
                [0.02, 1.0],
            ],
        }
    }
}

/// Купол или шатёр над контуром.
pub(super) fn add_dome(
    mesh: &mut TileMeshBuilder,
    ring: &[[f64; 2]],
    [base, height]: [f64; 2],
    shape: DomeShape,
    color: Rgb,
    material: i16,
    alpha: f64,
) {
    let count = ring.len() as f64;
    let center = ring.iter().fold([0.0, 0.0], |[x, y], point| [x + point[0] / count, y + point[1] / count]);
    let offsets: Vec<[f64; 2]> = ring.iter().map(|point| [point[0] - center[0], point[1] - center[1]]).collect();
    let mean_radius = offsets.iter().fold(0.0, |sum, &[x, y]| sum + length2(x, y) / count);
    let profile = shape.profile();
    let mut below_row: Vec<u32> = vec![];
    for (level, &[radius_share, height_share]) in profile.iter().enumerate() {
        let (below, above) = (profile[level.saturating_sub(1)], profile[(level + 1).min(profile.len() - 1)]);
        let out = (above[0] - below[0]) * mean_radius;
        let up = (above[1] - below[1]) * height;
        let length = or(length2(out, up), 1.0);
        let row: Vec<u32> = (0..=ring.len())
            .map(|i| {
                let [x, y] = offsets[i % ring.len()];
                let radius = or(length2(x, y), 1.0);
                let at = [center[0] + x * radius_share, base + height * height_share, -(center[1] + y * radius_share)];
                let normal = [((x / radius) * up) / length, -out / length, ((-y / radius) * up) / length];
                mesh.add_vertex_with_alpha(at, material, normal, color, [i as f64, level as f64], alpha)
            })
            .collect();
        for (below, above) in below_row.windows(2).zip(row.windows(2)) {
            mesh.add_quad(below[0], below[1], above[1], above[0]);
        }
        below_row = row;
    }
}
