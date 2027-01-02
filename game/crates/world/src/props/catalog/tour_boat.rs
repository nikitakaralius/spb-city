use std::f64::consts::PI;

use shared::geometry::PropMesh;
use shared::js;

use super::add_face;

const HULL_COLOR: [f64; 4] = [0.75, 0.74, 0.7, 0.0];
const BOTTOM_COLOR: [f64; 4] = [0.12, 0.05, 0.035, 0.0];
const WOOD_COLOR: [f64; 4] = [0.3, 0.17, 0.08, 0.0];
const RAIL_COLOR: [f64; 4] = [0.24, 0.12, 0.055, 0.0];
const WHEEL_COLOR: [f64; 4] = [0.05, 0.045, 0.04, 0.0];

const UP: [f64; 3] = [0.0, 1.0, 0.0];

/// Шпангоуты: место вдоль катера, полуширина, низ днища.
const FRAMES: [[f64; 3]; 5] = [[-3.6, 1.1, -0.35], [-2.0, 1.25, -0.45], [0.6, 1.2, -0.45], [2.4, 0.85, -0.35], [3.7, 0.12, 0.1]];

fn gunwale_height(z: f64) -> f64 {
    0.75 + js::max(0.0, z) * 0.08
}

/// Полуширина борта на расстоянии z от середины катера.
fn half_width_at(z: f64) -> f64 {
    let pair = FRAMES.windows(2).find(|pair| z <= pair[1][0]).unwrap_or(&FRAMES[3..]);
    let (from, to) = (pair[0], pair[1]);
    let t = (z - from[0]) / (to[0] - from[0]);
    from[1] + (to[1] - from[1]) * t
}

fn add_hull(mesh: &mut PropMesh) {
    let mut previous: Option<[u32; 6]> = None;
    for [z, half_width, keel] in FRAMES {
        let top = gunwale_height(z);
        let section = [
            ([-half_width, top], [-0.9, 0.2, 0.0], HULL_COLOR),
            ([-half_width * 0.9, 0.3], [-0.9, 0.2, 0.0], BOTTOM_COLOR),
            ([-half_width * 0.45, keel], [0.0, -1.0, 0.0], BOTTOM_COLOR),
            ([half_width * 0.45, keel], [0.0, -1.0, 0.0], BOTTOM_COLOR),
            ([half_width * 0.9, 0.3], [0.9, 0.2, 0.0], BOTTOM_COLOR),
            ([half_width, top], [0.9, 0.2, 0.0], HULL_COLOR),
        ]
        .map(|([x, y], normal, color)| mesh.add_vertex([x, y, z], normal, color));
        if let Some(previous) = previous {
            for i in 0..5 {
                mesh.add_quad([previous[i], previous[i + 1], section[i + 1], section[i]]);
            }
        }
        previous = Some(section);
    }
}

/// Дощатая палуба на носу.
fn add_foredeck(mesh: &mut PropMesh) {
    let camber = |across: f64| 0.07 * (1.0 - across * across) - 0.015;
    for pair in [1.15, 1.8, 2.4, 2.9, 3.3, 3.72].windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let point = |z: f64, across: f64| [half_width_at(z) * across, gunwale_height(z) + camber(across), z];
        for plank in 0..8 {
            let (start, end) = ((f64::from(plank) - 4.0) / 4.0, (f64::from(plank) - 3.0) / 4.0);
            let color = if plank % 2 == 1 { [0.5, 0.31, 0.15, 0.0] } else { [0.42, 0.25, 0.12, 0.0] };
            add_face(mesh, &[point(from, start), point(to, start), point(to, end), point(from, end)], UP, color);
        }
    }
}

/// Деревянный планширь вдоль бортов.
fn add_gunwales(mesh: &mut PropMesh) {
    for pair in [-3.6, -2.0, -0.7, 0.6, 1.5, 2.4, 3.1, 3.7].windows(2) {
        let (from, to) = (pair[0], pair[1]);
        for side in [1.0, -1.0] {
            let outer = |z: f64, lift: f64| [side * (half_width_at(z) + 0.05), gunwale_height(z) + lift, z];
            let inner = |z: f64| [side * js::max(0.0, half_width_at(z) - 0.1), gunwale_height(z) + 0.035, z];
            let mut top = [outer(from, 0.035), outer(to, 0.035), inner(to), inner(from)];
            let mut edge = [outer(from, -0.05), outer(to, -0.05), top[1], top[0]];
            if side > 0.0 {
                top = [top[0], top[3], top[2], top[1]];
                edge.reverse();
            }
            add_face(mesh, &top, UP, RAIL_COLOR);
            add_face(mesh, &edge, [side, 0.0, 0.0], RAIL_COLOR);
        }
    }
}

fn add_steering_wheel(mesh: &mut PropMesh) {
    let [x, y, z] = [0.0, 1.02, 0.63];
    let rim_point = |angle: f64, radius: f64| {
        let (cos, sin) = (js::cos(angle), js::sin(angle));
        [x + cos * radius, y + sin * radius * 0.9, z - sin * radius * 0.35]
    };
    for segment in 0..16 {
        let angle = f64::from(segment) * PI / 8.0;
        let next_angle = angle + PI / 8.0;
        for ([from, to], normal) in [([0.155, 0.19], [0.0, 0.4, -0.9]), ([0.19, 0.155], [0.0, 0.4, 0.9])] {
            let rim = [rim_point(angle, from), rim_point(next_angle, from), rim_point(next_angle, to), rim_point(angle, to)];
            add_face(mesh, &rim, normal, WHEEL_COLOR);
        }
    }
    mesh.block([x, y - 0.012, z - 0.01], [0.34, 0.024, 0.02], [0.5, 0.5, 0.52, 0.0]);
    mesh.block([x, y - 0.15, z - 0.005], [0.03, 0.16, 0.02], [0.5, 0.5, 0.52, 0.0]);
}

/// прогулочный катер
pub fn tour_boat(mesh: &mut PropMesh) {
    add_hull(mesh);
    mesh.block([0.0, 0.1, -0.6], [2.1, 0.06, 6.0], WOOD_COLOR);
    add_foredeck(mesh);
    add_gunwales(mesh);
    mesh.block([0.0, 1.1, 3.45], [0.06, 0.09, 0.3], [0.6, 0.6, 0.62, 0.0]);
    for side in [1.0, -1.0] {
        mesh.block([side * 0.62, 0.98, 1.95], [0.05, 0.07, 0.26], [0.6, 0.6, 0.62, 0.0]);
    }
    add_steering_wheel(mesh);
    for gauge_x in [-0.52, -0.34, 0.34, 0.52] {
        mesh.block([gauge_x, 0.7, 0.712], [0.13, 0.13, 0.02], [0.7, 0.68, 0.62, 0.0]);
        mesh.block([gauge_x, 0.72, 0.7], [0.09, 0.09, 0.02], [0.03, 0.03, 0.035, 0.0]);
    }
    for bench_z in [-2.6, -1.4] {
        mesh.block([0.0, 0.1, bench_z], [1.7, 0.42, 0.45], [0.35, 0.1, 0.08, 0.0]);
    }
    mesh.block([0.0, 0.1, 0.9], [1.5, 0.8, 0.35], WOOD_COLOR);
    for post_x in [-0.76, -0.26, 0.26, 0.76] {
        mesh.block([post_x * 0.97, 0.9, 1.02], [0.035, 0.4, 0.035], [0.62, 0.62, 0.64, 0.0]);
    }
    mesh.block([0.0, 1.3, 1.02], [1.54, 0.035, 0.045], [0.62, 0.62, 0.64, 0.0]);
    mesh.block([0.0, 0.9, 1.02], [1.54, 0.03, 0.05], [0.62, 0.62, 0.64, 0.0]);
    mesh.block([0.0, 0.1, -3.6], [2.1, 0.72, 0.1], HULL_COLOR);
}
