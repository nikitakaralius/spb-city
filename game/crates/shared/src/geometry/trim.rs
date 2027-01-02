use std::f64::consts::{FRAC_PI_2, PI};

use super::PropMesh;
use crate::js;
use crate::math::length2;

const STONE: [f64; 4] = [1.0, 1.0, 1.0, 0.23];

/// Лепнина окна.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum FacadeTrim {
    StraightPediment,
    TriangularPediment,
    CurvedPediment,
    WindowSill,
    Keystone,
    Mascaron,
}

const CORNICE: [[f64; 2]; 8] = [[0.0, 0.0], [0.0, 0.13], [0.035, 0.15], [0.06, 0.24], [0.1, 0.26], [0.1, 0.3], [0.13, 0.31], [0.16, 0.0]];
const BRACKET: [[f64; 2]; 8] = [[0.0, 0.0], [0.0, 0.05], [0.05, 0.09], [0.13, 0.075], [0.2, 0.1], [0.27, 0.19], [0.3, 0.2], [0.3, 0.0]];
const PEDIMENT: [[f64; 2]; 6] = [[0.0, 0.02], [0.0, 0.2], [0.03, 0.22], [0.05, 0.29], [0.09, 0.31], [0.12, 0.02]];
const SILL: [[f64; 2]; 7] = [[-0.13, 0.0], [-0.12, 0.1], [-0.09, 0.12], [-0.075, 0.18], [-0.02, 0.2], [0.0, 0.2], [0.03, 0.0]];
const SILL_BRACKET: [[f64; 2]; 5] = [[-0.3, 0.0], [-0.28, 0.05], [-0.2, 0.09], [-0.13, 0.15], [-0.13, 0.0]];
const KEYSTONE_CAP: [[f64; 2]; 4] = [[0.47, 0.0], [0.47, 0.25], [0.47 + 0.05, 0.27], [0.47 + 0.07, 0.0]];

impl FacadeTrim {
    pub const ALL: [Self; 6] =
        [Self::StraightPediment, Self::TriangularPediment, Self::CurvedPediment, Self::WindowSill, Self::Keystone, Self::Mascaron];

    pub fn draw(self, mesh: &mut PropMesh) {
        match self {
            Self::StraightPediment => add_straight_pediment(mesh),
            Self::TriangularPediment => add_triangular_pediment(mesh),
            Self::CurvedPediment => add_curved_pediment(mesh),
            Self::WindowSill => add_window_sill(mesh),
            Self::Keystone => add_keystone(mesh),
            Self::Mascaron => add_mascaron(mesh),
        }
    }
}

fn raised<const SIZE: usize>(profile: [[f64; 2]; SIZE], lift: f64) -> [[f64; 2]; SIZE] {
    profile.map(|[y, z]| [y + lift, z])
}

/// Вытягивает профиль вдоль окна, `lift` поднимает его дугой или углом.
fn extrude(mesh: &mut PropMesh, profile: &[[f64; 2]], x0: f64, x1: f64, lift: impl Fn(f64) -> f64, segments: u32) {
    let total = f64::from(segments);
    for segment in 0..segments {
        let segment = f64::from(segment);
        let xa = x0 + (x1 - x0) * segment / total;
        let xb = x0 + (x1 - x0) * (segment + 1.0) / total;
        let (lift_a, lift_b) = (lift(xa), lift(xb));
        let slope = (lift_b - lift_a) / (xb - xa) / 1.9;
        for pair in profile.windows(2) {
            let ([y0, z0], [y1, z1]) = (pair[0], pair[1]);
            let length = js::or(length2(y1 - y0, z1 - z0), 1.0);
            let normal_y = -(z1 - z0) / length;
            let normal = [-slope * normal_y, normal_y, (y1 - y0) / length];
            let quad = [[xa, y0 + lift_a, z0], [xb, y0 + lift_b, z0], [xb, y1 + lift_b, z1], [xa, y1 + lift_a, z1]]
                .map(|corner| mesh.add_vertex(corner, normal, STONE));
            mesh.add_quad(quad);
        }
    }
    for (x, direction) in [(x0, -1.0), (x1, 1.0)] {
        let cap: Vec<u32> = profile.iter().map(|[y, z]| mesh.add_vertex([x, y + lift(x), *z], [direction, 0.0, 0.0], STONE)).collect();
        mesh.add_fan(&cap);
    }
}

fn extrude_straight(mesh: &mut PropMesh, profile: &[[f64; 2]], x0: f64, x1: f64) {
    extrude(mesh, profile, x0, x1, |_| 0.0, 1);
}

fn add_ellipsoid(mesh: &mut PropMesh, center: [f64; 3], radii: [f64; 3], columns: u32, rows: u32) {
    let mut previous: Option<Vec<u32>> = None;
    for row in 0..=rows {
        let latitude = -FRAC_PI_2 + PI * f64::from(row) / f64::from(rows);
        let ring: Vec<u32> = (0..=columns)
            .map(|column| {
                let longitude = -FRAC_PI_2 + PI * f64::from(column) / f64::from(columns);
                let direction = [js::cos(latitude) * js::sin(longitude), js::sin(latitude), js::cos(latitude) * js::cos(longitude)];
                mesh.add_vertex(std::array::from_fn(|axis| center[axis] + direction[axis] * radii[axis]), direction, STONE)
            })
            .collect();
        if let Some(previous) = previous {
            for i in 0..columns as usize {
                mesh.add_quad([previous[i], previous[i + 1], ring[i + 1], ring[i]]);
            }
        }
        previous = Some(ring);
    }
}

fn add_straight_pediment(mesh: &mut PropMesh) {
    extrude_straight(mesh, &raised(CORNICE, 0.32), -0.5, 0.5);
    for side in [-1.0, 1.0] {
        extrude_straight(mesh, &raised(BRACKET, 0.03), side * 0.42 - 0.04, side * 0.42 + 0.04);
    }
}

fn add_triangular_pediment(mesh: &mut PropMesh) {
    add_straight_pediment(mesh);
    let rise = |x: f64| 0.42 * (1.0 - x.abs() * 2.0);
    let profile = raised(PEDIMENT, 0.46);
    extrude(mesh, &profile, -0.52, 0.0, rise, 1);
    extrude(mesh, &profile, 0.0, 0.52, rise, 1);
    let gable = [[-0.5, 0.48, 0.06], [0.5, 0.48, 0.06], [0.0, 0.92, 0.06]].map(|corner| mesh.add_vertex(corner, [0.0, 0.0, 1.0], STONE));
    mesh.indices.extend(gable);
    add_ellipsoid(mesh, [0.0, 0.62, 0.06], [0.07, 0.1, 0.09], 6, 5);
}

fn add_curved_pediment(mesh: &mut PropMesh) {
    add_straight_pediment(mesh);
    let rise = |x: f64| 0.4 * js::max(0.0, 1.0 - x * x * 3.7).sqrt();
    extrude(mesh, &raised(PEDIMENT, 0.46), -0.52, 0.52, rise, 8);
    let mut fan = vec![mesh.add_vertex([0.0, 0.48, 0.06], [0.0, 0.0, 1.0], STONE)];
    for step in 0..=8 {
        let x = -0.5 + f64::from(step) / 8.0;
        fan.push(mesh.add_vertex([x, 0.48 + rise(x), 0.06], [0.0, 0.0, 1.0], STONE));
    }
    mesh.add_fan(&fan);
    add_ellipsoid(mesh, [0.0, 0.62, 0.06], [0.09, 0.11, 0.1], 6, 5);
    for side in [-1.0, 1.0] {
        add_ellipsoid(mesh, [side * 0.2, 0.56, 0.06], [0.09, 0.05, 0.06], 5, 4);
    }
}

fn add_window_sill(mesh: &mut PropMesh) {
    extrude_straight(mesh, &SILL, -0.5, 0.5);
    for side in [-1.0, 1.0] {
        extrude_straight(mesh, &SILL_BRACKET, side * 0.41 - 0.035, side * 0.41 + 0.035);
    }
}

fn add_keystone(mesh: &mut PropMesh) {
    let mut add = |corners: [[f64; 3]; 4], normal: [f64; 3]| {
        let quad = corners.map(|corner| mesh.add_vertex(corner, normal, STONE));
        mesh.add_quad(quad);
    };
    add([[-0.12, -0.02, 0.17], [0.12, -0.02, 0.17], [0.19, 0.47, 0.22], [-0.19, 0.47, 0.22]], [0.0, -0.1, 1.0]);
    add([[-0.12, -0.02, 0.0], [-0.12, -0.02, 0.17], [-0.19, 0.47, 0.22], [-0.19, 0.47, 0.0]], [-1.0, -0.15, 0.0]);
    add([[0.12, -0.02, 0.17], [0.12, -0.02, 0.0], [0.19, 0.47, 0.0], [0.19, 0.47, 0.22]], [1.0, -0.15, 0.0]);
    add([[-0.12, -0.02, 0.0], [0.12, -0.02, 0.0], [0.12, -0.02, 0.17], [-0.12, -0.02, 0.17]], [0.0, -1.0, 0.0]);
    extrude_straight(mesh, &KEYSTONE_CAP, -0.23, 0.23);
}

fn add_mascaron(mesh: &mut PropMesh) {
    const FACE_Y: f64 = 0.24;
    add_keystone(mesh);
    add_ellipsoid(mesh, [0.0, FACE_Y, 0.2], [0.115, 0.16, 0.1], 8, 8);
    add_ellipsoid(mesh, [0.0, FACE_Y - 0.01, 0.29], [0.02, 0.05, 0.045], 4, 4);
    add_ellipsoid(mesh, [0.0, FACE_Y + 0.045, 0.265], [0.085, 0.018, 0.035], 6, 3);
    add_ellipsoid(mesh, [0.0, FACE_Y - 0.085, 0.27], [0.045, 0.016, 0.03], 5, 3);
    add_ellipsoid(mesh, [0.0, FACE_Y - 0.17, 0.22], [0.075, 0.08, 0.07], 6, 4);
    for side in [-1.0, 1.0] {
        add_ellipsoid(mesh, [side * 0.045, FACE_Y - 0.03, 0.265], [0.035, 0.035, 0.03], 4, 3);
        for curl in 0..4 {
            let curl = f64::from(curl);
            let x = side * (0.1 + 0.028 * js::sin(curl * 1.4));
            add_ellipsoid(mesh, [x, FACE_Y + 0.13 - curl * 0.085, 0.18], [0.05, 0.055, 0.07], 5, 4);
        }
    }
    add_ellipsoid(mesh, [0.0, FACE_Y + 0.17, 0.21], [0.09, 0.05, 0.07], 6, 4);
}
