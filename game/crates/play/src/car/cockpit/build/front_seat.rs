use std::f64::consts::PI;

use shared::js::{cos, max, min, pow, sign, sin};

use super::colors::BLACK_PLASTIC;
use super::mesh::{CockpitMesh, Place, Skin};

/// Высота салазок.
#[expect(clippy::approx_constant, reason = "высота, а не доля круга")]
const RAIL: f64 = 0.318;

fn add_cushion(mesh: &mut CockpitMesh, seat_x: f64, seat_z: f64, seat_half_width: f64) {
    mesh.paint([0.13, 0.085, 0.058], Skin::Leather);
    mesh.surface(
        |u, v| {
            let across = u * 2.0 - 1.0;
            let edge_falloff = 1.0 - pow(across.abs(), 6.0);
            [
                seat_x + across * seat_half_width,
                0.46 + 0.115 * pow(edge_falloff, 0.5) + 0.03 * v - 0.018 * (1.0 - across * across) * sin(v * PI),
                seat_z - 0.28 + v * 0.54,
            ]
        },
        16,
        8,
    );
    mesh.mapped_surface(
        |u, v| {
            let angle = u * PI;
            let edge_falloff = 1.0 - pow(f64::abs(v * 2.0 - 1.0), 6.0);
            [
                seat_x + (v * 2.0 - 1.0) * seat_half_width,
                0.42 + (sin(angle - PI / 2.0) * 0.5 + 0.5) * (0.04 + 0.115 * pow(edge_falloff, 0.5)),
                seat_z - 0.28 - 0.04 * cos(angle - PI / 2.0) * edge_falloff,
            ]
        },
        6,
        12,
        [0.0, 2.5, 1.0, 2.5],
    );
    for side in [-1.0, 1.0] {
        mesh.mapped_surface(
            |u, v| [seat_x + side * (seat_half_width + 0.008 * sin(u * PI)), 0.38 + u * (0.082 + 0.03 * v), seat_z - 0.285 + v * 0.545],
            4,
            1,
            [0.0, 2.5, 1.0, 2.5],
        );
    }
    mesh.mapped_surface(|u, v| [seat_x + (u * 2.0 - 1.0) * seat_half_width, 0.38 + v * 0.06, seat_z - 0.272], 1, 1, [0.0, 2.5, 1.0, 2.5]);
    mesh.paint([0.03, 0.03, 0.033], Skin::Plastic);
    mesh.block([seat_x, 0.365, seat_z - 0.01], [seat_half_width - 0.012, 0.026, 0.26], 0.012);
    for side in [-1.0, 1.0] {
        mesh.paint([0.1, 0.1, 0.105], Skin::Chrome);
        mesh.block([seat_x + side * (seat_half_width - 0.05), RAIL, seat_z], [0.014, 0.026, 0.27], 0.006);
    }
}

fn add_backrest(mesh: &mut CockpitMesh, seat_x: f64, seat_z: f64, seat_half_width: f64) {
    let soft_sign = |amount: f64| pow(f64::abs(amount), 0.45) * sign(amount);
    let stripes = |u: f64, v: f64, point: [f64; 3]| {
        [(point[0] - seat_x + seat_half_width) / (2.0 * seat_half_width), if sin(u * 2.0 * PI) < 0.05 { v } else { 2.5 }]
    };
    mesh.paint([0.13, 0.085, 0.058], Skin::Leather);
    let backrest_z = |y: f64| seat_z + 0.2 + (y - 0.55) * 0.32;
    mesh.striped_surface(
        |u, v| {
            let angle = u * 2.0 * PI;
            let cap_shrink = if v < 0.86 { 1.0 } else { f64::sqrt(max(0.0, 1.0 - pow((v - 0.86) / 0.14, 2.0))) };
            let y = if v < 0.86 { 0.44 + (v / 0.86) * 0.56 } else { 1.0 + sin((((v - 0.86) / 0.14) * PI) / 2.0) * 0.055 };
            let cap_width = max(cap_shrink, 0.001);
            let side_curve = soft_sign(cos(angle));
            let front_curve = soft_sign(sin(angle));
            [
                seat_x + side_curve * (seat_half_width - 0.02 * v * v) * (0.6 + 0.4 * cap_width),
                y,
                backrest_z(y)
                    + 0.01
                    + front_curve * (if front_curve < 0.0 { 0.075 } else { 0.055 }) * cap_width
                    + (if front_curve < 0.0 { 0.018 * (1.0 - side_curve * side_curve) * sin(min(1.0, v * 1.1) * PI) } else { 0.0 }),
            ]
        },
        32,
        16,
        stripes,
    );
    mesh.paint([0.1, 0.065, 0.045], Skin::Leather);
    mesh.place = Some(Place::at([seat_x, 0.72, backrest_z(0.72) + 0.066]).pitch(0.31));
    mesh.block([0.0, 0.0, 0.0], [seat_half_width - 0.05, 0.11, 0.007], 0.007);
    mesh.place = None;
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.place = Some(Place::at([seat_x + sign(seat_x) * (seat_half_width + 0.012), 0.45, seat_z + 0.2]).yaw((sign(seat_x) * PI) / 2.0));
    mesh.revolve(&[[0.0, 0.022], [0.03, 0.02], [0.034, 0.0]], 16);
    mesh.place = None;
}

/// передние кресла: подушка и спинка с ручкой наклона
pub(super) fn add_front_seats(mesh: &mut CockpitMesh) {
    for seat_x in [-0.36, 0.36] {
        add_cushion(mesh, seat_x, 0.3, 0.245);
        add_backrest(mesh, seat_x, 0.3, 0.245);
    }
}
