use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::Sign;
use super::colors::WHITE;
use super::mesh::{CockpitMesh, Part, Place, Skin};

/// ремень водителя с замком
pub(super) fn add_seat_belt(mesh: &mut CockpitMesh) {
    mesh.paint([0.02, 0.02, 0.022], Skin::Cloth);
    mesh.surface(
        |u, v| {
            let belt_center = [-0.552 + 0.464 * v, 1.15 - 0.53 * v, 0.405 - 0.045 * v];
            [belt_center[0] + (u - 0.5) * 0.03, belt_center[1] + (u - 0.5) * 0.03, belt_center[2] - 0.02 * sin(v * PI)]
        },
        1,
        8,
    );
    mesh.paint([0.03, 0.03, 0.033], Skin::Plastic);
    mesh.place = Some(Place::at([-0.075, 0.585, 0.36]).roll(0.6));
    mesh.block([0.0, 0.0, 0.0], [0.017, 0.034, 0.011], 0.006);
    mesh.paint([0.5, 0.02, 0.015], Skin::Plastic);
    mesh.block([0.0, 0.026, 0.008], [0.011, 0.006, 0.005], 0.002);
    mesh.place = None;
}

/// записка на панели и пончик на салфетке
pub(super) fn add_dashboard_clutter(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::at([0.33, 0.938, -0.47]).pitch(-0.62).yaw(-0.42).roll(0.05));
    mesh.paint(WHITE, Skin::Picture);
    mesh.decal([0.0, 0.0, 0.0], 0.052, 0.039, Sign::StickyNote);
    mesh.place = None;
    mesh.paint([0.62, 0.6, 0.56], Skin::Cloth);
    mesh.place = Some(Place::at([0.03, 0.909, -0.5]).pitch(-PI / 2.0 + 0.02).roll(0.4));
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.055, (v * 2.0 - 1.0) * 0.05, 0.004 * sin(u * 9.0) * sin(v * 7.0)], 6, 6);
    mesh.place = None;
    let mut donut = [[0.0; 3]; 22];
    for (k, point) in (0..).zip(&mut donut) {
        let angle = (f64::from(k) / 22.0) * 2.0 * PI;
        *point = [0.03 + sin(angle) * 0.023, 0.927, -0.5 + cos(angle) * 0.023];
    }
    mesh.paint([0.5, 0.27, 0.1], Skin::Cloth);
    mesh.ring(&donut, 0.0155, 10);
    mesh.paint([0.85, 0.84, 0.8], Skin::Cloth);
    for point in &mut donut {
        point[1] += 0.0035;
    }
    mesh.ring(&donut, 0.0137, 10);
}

/// ёлочка на зеркале: деталь 7, она качается
pub(super) fn add_air_freshener(mesh: &mut CockpitMesh) {
    mesh.part = Part::Freshener;
    mesh.paint([0.5, 0.5, 0.45], Skin::Cloth);
    mesh.tube(&[[0.0, 0.0, 0.0], [0.0, -0.045, 0.0]], 0.0008, 4);
    mesh.paint([0.02, 0.24, 0.06], Skin::Cloth);
    for side in [-1.0, 1.0] {
        let tree = [
            [0.0, -0.043],
            [0.012, -0.062],
            [0.007, -0.062],
            [0.02, -0.083],
            [0.012, -0.083],
            [0.029, -0.108],
            [0.005, -0.108],
            [0.005, -0.12],
            [-0.005, -0.12],
            [-0.005, -0.108],
            [-0.029, -0.108],
            [-0.012, -0.083],
            [-0.02, -0.083],
            [-0.007, -0.062],
            [-0.012, -0.062],
        ]
        .map(|[x, y]| mesh.add_vertex([x, y, side * 0.0012], [0.0, 0.0, side], [0.0; 2]));
        let triangles = [[0, 1, 14], [2, 3, 12], [2, 12, 13], [4, 5, 10], [4, 10, 11], [6, 7, 8], [6, 8, 9]];
        mesh.indices.extend(triangles.as_flattened().iter().map(|&corner: &usize| tree[corner]));
    }
    mesh.paint([0.85, 0.8, 0.3], Skin::Cloth);
    mesh.block([0.0, -0.098, 0.0], [0.014, 0.004, 0.002], 0.001);
    mesh.part = Part::Body;
}
