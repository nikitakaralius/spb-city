//! Сверка с three 0.188 бит в бит. Эталон снимает `node game/tools/math-reference.ts`, порядок входов там такой же.
#![cfg(target_arch = "aarch64")]

use std::f64::consts::FRAC_PI_2;

use shared::digest::{Dice, Digest};
use shared::math::*;

const ORDERS: [EulerOrder; 6] = [EulerOrder::XYZ, EulerOrder::YXZ, EulerOrder::ZXY, EulerOrder::ZYX, EulerOrder::YZX, EulerOrder::XZY];
const DEPTHS: [Depth; 3] = [Depth::Symmetric, Depth::Unit, Depth::Reversed];

fn check(name: &str, seed: u32, mut run: impl FnMut(&mut Dice, &mut Digest, usize)) {
    // Arrange
    let table: serde_json::Value = serde_json::from_str(include_str!("math.json")).unwrap();
    let mut dice = Dice::new(seed);
    let mut digest = Digest::new();

    // Act
    for round in 0..2000 {
        run(&mut dice, &mut digest, round);
    }

    // Assert
    assert_eq!(digest.hex(), table[name].as_str().unwrap());
}

fn vector(dice: &mut Dice, reach: f64) -> Vec3 {
    let x = dice.between(-reach, reach);
    let y = dice.between(-reach, reach);
    Vec3::new(x, y, dice.between(-reach, reach))
}

fn euler(dice: &mut Dice, round: usize) -> Euler {
    let Vec3 { x, y, z } = vector(dice, 4.0);
    Euler::new(x, y, z, ORDERS[round % 6])
}

fn pose(dice: &mut Dice, round: usize) -> Mat4 {
    let place = vector(dice, 500.0);
    let turn = Quat::from(euler(dice, round));
    Mat4::compose(place, turn, vector(dice, 3.0))
}

fn angles(euler: Euler) -> [f64; 3] {
    [euler.x, euler.y, euler.z]
}

#[test]
fn vector_operations_random_inputs_match_three() {
    check("vector", 1, |dice, digest, _| {
        let (a, b) = (vector(dice, 10.0), vector(dice, 10.0));
        let t = dice.between(-1.0, 2.0);
        for v in [
            a.cross(b),
            a.normalized(),
            a.lerp(b, t),
            a.with_length(t),
            a.project_on(b),
            a.reflect(b.normalized()),
            a / t,
            a.clamp(b.min(a), b),
            Vec3::ZERO.normalized(),
        ] {
            digest.numbers(&v.to_array());
        }
        digest.numbers(&[a.dot(b), a.length(), a.distance(b), a.angle_to(b)]);
    });
}

#[test]
fn euler_angles_random_inputs_match_three() {
    check("euler", 2, |dice, digest, round| {
        let order = ORDERS[round % 6];
        let source = euler(dice, round);
        let turn = Quat::from(source);
        let matrix = Mat4::from(source);
        digest.numbers(&matrix.elements).numbers(&turn.to_array());
        digest.numbers(&angles(Euler::from_matrix(&matrix, order)));
        digest.numbers(&angles(Euler::from_quat(turn, ORDERS[(round + 1) % 6])));
        let straight = Euler::new(FRAC_PI_2, FRAC_PI_2, FRAC_PI_2, order);
        digest.numbers(&angles(Euler::from_matrix(&Mat4::from(straight), order)));
    });
}

#[test]
fn quaternion_operations_random_inputs_match_three() {
    check("quaternion", 3, |dice, digest, round| {
        let a = Quat::from(euler(dice, round));
        let axis = vector(dice, 10.0).normalized();
        let b = Quat::from_axis_angle(axis, dice.between(-7.0, 7.0));
        let t = dice.unit();
        let near = a.slerp(b, 0.001);
        let point = vector(dice, 10.0);
        for q in [
            b,
            a * b,
            a.slerp(b, t),
            a.slerp(near, t),
            a.inverse(),
            Quat::from_matrix(&Mat4::from(a)),
            Quat::between(axis, point.normalized()),
            Quat::between(axis, -axis),
        ] {
            digest.numbers(&q.to_array());
        }
        digest.numbers(&a.rotate(point).to_array());
        digest.number(a.angle_to(b));
    });
}

#[test]
fn matrix_operations_random_inputs_match_three() {
    check("matrix", 4, |dice, digest, round| {
        let (a, b) = (pose(dice, round), pose(dice, round + 1));
        let angle = dice.between(-7.0, 7.0);
        let (p, q) = (vector(dice, 10.0), vector(dice, 10.0));
        let (place, turn, scale) = a.decompose();
        digest.numbers(&place.to_array()).numbers(&turn.to_array()).numbers(&scale.to_array());
        let near = dice.between(0.01, 1.0);
        for m in [
            a,
            a * b,
            a.inverse(),
            a.transposed(),
            Mat4::rotation_x(angle),
            Mat4::rotation_y(angle),
            Mat4::rotation_z(angle),
            Mat4::rotation_axis(p.normalized(), angle),
            Mat4::translation(1.0, 2.0, 3.0) * Mat4::scaling(2.0, 3.0, 4.0),
            Mat4::look_at(p, q, Vec3::Y),
            Mat4::look_at(p, p, Vec3::Z),
            a.with_position(p),
            a.scaled(p),
        ] {
            digest.numbers(&m.elements);
        }
        for depth in DEPTHS {
            digest.numbers(&Mat4::perspective([-1.0, 1.5, 0.7, -0.6], near, 900.0, depth).elements);
            digest.numbers(&Mat4::orthographic([-10.0, 15.0, 7.0, -6.0], near, 900.0, depth).elements);
        }
        digest.numbers(&[a.determinant(), a.max_scale()]);
        digest.numbers(&a.transform_point(p).to_array()).numbers(&a.transform_direction(p).to_array());
        digest.numbers(&(a * p.extend(angle)).to_array());
        let normals = Mat3::for_normals(&a);
        digest.numbers(&normals.elements).numbers(&(normals * p).to_array());
        digest.numbers(&(normals * Mat3::from(&b)).elements);
    });
}

#[test]
fn bounds_random_points_match_three() {
    check("bounds", 5, |dice, digest, round| {
        let points: Vec<Vec3> = (0..5).map(|_| vector(dice, 50.0)).collect();
        let bounds: Box3 = points.iter().copied().collect();
        let matrix = pose(dice, round);
        let moved = bounds.transformed(&matrix);
        let sphere = Sphere::around(points.iter().copied());
        let far = sphere.transformed(&matrix);
        digest.numbers(&[bounds.center().to_array(), bounds.size().to_array()].concat());
        let (center, far_center) = (sphere.center, far.center);
        let mut row = [moved.min.to_array(), moved.max.to_array()].concat();
        row.extend([center.x, center.y, center.z, sphere.radius, far_center.x, far_center.y, far_center.z, far.radius]);
        row.push(bounds.bounding_sphere().radius);
        digest.numbers(&row);
        let view = Mat4::perspective([-1.0, 1.0, 0.6, -0.6], 1.0, 400.0, Depth::Symmetric) * pose(dice, round).inverse();
        for depth in DEPTHS {
            let frustum = Frustum::from_matrix(&view, depth);
            for plane in frustum.planes {
                digest.numbers(&plane.normal.extend(plane.constant).to_array());
            }
            let seen = [frustum.intersects_sphere(&sphere), frustum.intersects_box(&bounds), frustum.contains(points[0])];
            digest.numbers(&seen.map(|is_seen| f64::from(u8::from(is_seen))));
        }
    });
}

#[test]
fn color_conversions_random_colors_match_three() {
    check("color", 6, |dice, digest, _| {
        let hex = dice.below(0x100_0000);
        let a = Color::from_hex(hex);
        let b = vector_unit(dice);
        digest.numbers(&a.to_array()).numbers(&a.lerp(b, dice.unit()).to_array()).numbers(&[b.to_hex(), a.to_hex()]);
        digest.numbers(&(b * a * 1.3).to_srgb().to_array());
    });
}

fn vector_unit(dice: &mut Dice) -> Color {
    let r = dice.unit();
    let g = dice.unit();
    Color::new(r, g, dice.unit())
}

#[test]
fn scalar_helpers_random_inputs_match_game() {
    check("scalar", 7, |dice, digest, _| {
        let x = dice.between(-900.0, 900.0);
        let y = dice.between(-900.0, 900.0);
        let t = dice.unit();
        digest.numbers(&[
            clamp(x, -100.0, 300.0),
            clamp01(x),
            lerp(x, y, t),
            fract(x),
            wrap_degrees(x),
            wrap_angle(x),
            lerp_degrees(x, y, t),
        ]);
    });
}

#[test]
fn inertia_uneven_frames_matches_game() {
    let mut inertia = Inertia::new(Spring { frequency: 9.0, damping: 0.4 });
    check("inertia", 8, |dice, digest, round| {
        let x = dice.between(-9.0, 9.0);
        let y = dice.between(-9.0, 9.0);
        let dt = dice.between(-0.001, 0.05);
        inertia.step(dt, (round % 7 != 0).then_some([x, y]), dice.between(-4.0, 4.0));
        digest.numbers(&[inertia.ahead(), inertia.aside()]);
    });
}
