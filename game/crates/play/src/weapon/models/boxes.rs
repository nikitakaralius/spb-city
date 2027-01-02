//! Ящики и рюкзак погибшего.

use std::f64::consts::PI;

use shared::js;
use shared::math::Vec3;

use super::mesh::{Bar, Mesh, MeshBuilder, Rgb};
use crate::weapon::catalog::v;

const POLYMER: Rgb = [0.035, 0.036, 0.04];
const LID_TOP: f64 = 0.36;
const LENGTH: f64 = 0.85;

/// Ящик с двумя обручами и ручками по торцам.
fn chest(body: Rgb, lid: Rgb, hoop: Rgb, hoops_at: f64) -> MeshBuilder {
    let mut to = MeshBuilder::default();
    to.bar(Bar::new(v(0.0, 0.14, 0.0), v(0.36, 0.28, 0.62), body).bevel(0.06));
    to.bar(Bar::new(v(0.0, 0.3, 0.0), v(0.4, 0.07, 0.66), lid));
    for z in [-hoops_at, hoops_at] {
        to.bar(Bar::new(v(0.0, 0.17, z), v(0.41, 0.345, 0.035), hoop).bevel(0.05));
    }
    for z in [-0.33, 0.33] {
        to.bar(Bar::new(v(0.0, 0.2, z), v(0.18, 0.03, 0.03), POLYMER).bevel(0.3));
    }
    to
}

pub fn build_crate() -> Mesh {
    const OLIVE: Rgb = [0.1, 0.13, 0.045];
    const LID: Rgb = [0.13, 0.165, 0.06];
    const YELLOW: Rgb = [0.85, 0.52, 0.04];
    const ANODIZED: Rgb = [0.8, 0.13, 0.02];
    const BRASS: Rgb = [0.72, 0.42, 0.1];
    let mut to = chest(OLIVE, LID, YELLOW, 0.2);
    for z in [-0.075, 0.0, 0.075] {
        for side in [-1.0, 1.0] {
            to.bar(Bar::new(v(side * 0.184, 0.13, z), v(0.006, 0.13, 0.035), BRASS));
            to.bar(Bar::new(v(side * 0.184, 0.21, z), v(0.006, 0.035, 0.02), ANODIZED));
        }
    }
    to.mesh
}

/// Ящик с модулем: того же размера, что оружейный, тёмный, с синими обручами.
pub fn build_module_crate() -> Mesh {
    const GRAPHITE: Rgb = [0.07, 0.085, 0.11];
    const LID: Rgb = [0.1, 0.12, 0.15];
    const BLUE: Rgb = [0.03, 0.26, 0.75];
    let mut to = chest(GRAPHITE, LID, BLUE, 0.25);
    for side in [-1.0, 1.0] {
        to.bar(Bar::new(v(side * 0.182, 0.15, 0.0), v(0.01, 0.1, 0.24), BLUE));
    }
    to.mesh
}

/// Ящик с аптечкой: белый, с зелёным крестом на крышке и на боках.
pub fn build_medkit() -> Mesh {
    const WHITE: Rgb = [0.62, 0.64, 0.62];
    const LID: Rgb = [0.74, 0.76, 0.74];
    const GREEN: Rgb = [0.02, 0.36, 0.12];
    let mut to = chest(WHITE, LID, GREEN, 0.25);
    to.bar(Bar::new(v(0.0, 0.345, 0.0), v(0.3, 0.02, 0.1), GREEN).bevel(0.1));
    to.bar(Bar::new(v(0.0, 0.345, 0.0), v(0.1, 0.021, 0.3), GREEN).bevel(0.1));
    for side in [-1.0, 1.0] {
        to.bar(Bar::new(v(side * 0.182, 0.15, 0.0), v(0.01, 0.06, 0.18), GREEN));
        to.bar(Bar::new(v(side * 0.182, 0.15, 0.0), v(0.011, 0.18, 0.06), GREEN));
    }
    to.mesh
}

/// Рюкзак погибшего: стоит на земле, сверху свёрнутый коврик. `open`: крышка с ковриком откинута назад.
pub fn build_bag(open: bool) -> Mesh {
    const CANVAS: Rgb = [0.2, 0.1, 0.035];
    const FLAP: Rgb = [0.28, 0.145, 0.05];
    const POCKET: Rgb = [0.15, 0.075, 0.028];
    const STRAP: Rgb = [0.03, 0.028, 0.026];
    const ROLL: Rgb = [0.09, 0.12, 0.05];
    const BUCKLE: Rgb = [0.75, 0.42, 0.06];
    const INSIDE: Rgb = [0.012, 0.01, 0.009];
    let mut to = MeshBuilder::default();
    to.bar(Bar::new(v(0.0, 0.24, 0.0), v(0.38, 0.48, 0.24), CANVAS).bevel(0.22));
    if open {
        to.bar(Bar::new(v(0.0, 0.478, 0.0), v(0.31, 0.012, 0.18), INSIDE).bevel(0.1));
        to.bar(Bar::new(v(0.0, 0.4, 0.2), v(0.4, 0.3, 0.09), FLAP).bevel(0.35).pitch(0.35));
    } else {
        to.bar(Bar::new(v(0.0, 0.44, -0.015), v(0.4, 0.12, 0.29), FLAP).bevel(0.35));
    }
    to.bar(Bar::new(v(0.0, 0.17, -0.15), v(0.27, 0.22, 0.09), POCKET));
    for side in [-1.0, 1.0] {
        to.bar(Bar::new(v(side * 0.215, 0.16, 0.0), v(0.07, 0.2, 0.15), POCKET).bevel(0.3));
        to.bar(Bar::new(v(side * 0.1, 0.32, -0.166), v(0.03, 0.2, 0.012), STRAP).bevel(0.1));
        to.bar(Bar::new(v(side * 0.1, 0.3, -0.176), v(0.045, 0.035, 0.012), BUCKLE));
        to.bar(Bar::new(v(side * 0.1, 0.26, 0.135), v(0.055, 0.36, 0.03), STRAP).bevel(0.3));
    }
    let (y, z) = if open { (0.31, 0.31) } else { (0.555, 0.0) };
    to.bar(Bar::new(v(0.0, y, z), v(0.13, 0.13, 0.46), ROLL).bevel(0.3).yaw(PI / 2.0));
    for side in [-1.0, 1.0] {
        to.bar(Bar::new(v(side * 0.13, y, z), v(0.14, 0.14, 0.03), STRAP).bevel(0.3).yaw(PI / 2.0));
    }
    to.mesh
}

/// Края модели.
pub fn edges_of(mesh: &Mesh) -> [Vec3; 2] {
    let edge = [Vec3::splat(f64::INFINITY), Vec3::splat(f64::NEG_INFINITY)];
    mesh.iter().map(|vertex| Vec3::from_slice(vertex)).fold(edge, |[low, high], place| [low.min(place), high.max(place)])
}

/// Кладёт оружие боком на крышку, все виды примерно одной длины, чтобы их было видно издалека.
pub fn lay_on_crate(mesh: &Mesh) -> Mesh {
    let [low, high] = edges_of(mesh);
    let scale = js::min(2.0, LENGTH / (high.z - low.z));
    let middle = [(low.y + high.y) / 2.0, (low.z + high.z) / 2.0];
    let lay = |&[x, y, z, nx, ny, nz, r, g, b]: &[f64; 9]| {
        [(middle[0] - y) * scale, LID_TOP + (x - low.x) * scale, (z - middle[1]) * scale, -ny, nx, nz, r, g, b]
    };
    mesh.iter().map(lay).collect()
}
