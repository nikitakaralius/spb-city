use std::sync::Arc;

use shared::js;
use shared::math::{Vec3, clamp01};

use super::{Environment, GRAVITY, Impact, Now, RigidBody, TIME_STEP};

/// Начало шага: запоминает положение и, если тело ушло, собирает его окружение.
pub(super) fn begin(body: &mut RigidBody, environment: &mut impl Environment) {
    body.remember_pose();
    let [x, z] = [body.place.x, body.place.z];
    let is_moved = body.surveyed.is_none_or(|[was_x, was_z]| {
        let (dx, dz) = (x - was_x, z - was_z);
        dx * dx + dz * dz > 0.09
    });
    if is_moved {
        body.surveyed = environment.survey(body).then_some([x, z]);
    }
    body.age += 1.0 / 60.0;
}

pub(super) fn apply_forces(index: usize, body: &mut RigidBody, now: Now, environment: &mut impl Environment) {
    body.velocity.y -= GRAVITY * TIME_STEP;
    let drag = if body.kind.is_ball { 0.12 } else { 0.08 };
    let linear = js::exp(-TIME_STEP * drag);
    let angular = js::exp(-TIME_STEP * body.kind.angular_damping);
    body.velocity.x *= linear;
    body.velocity.z *= linear;
    body.spin = body.spin * angular;
    if body.around.is_over_water {
        float(index, body, now, environment);
    }
}

/// Вода выталкивает погружённые точки тела, тормозит его и несёт по течению.
fn float(index: usize, body: &mut RigidBody, now: Now, environment: &mut impl Environment) {
    let kind = Arc::clone(&body.kind);
    let level = environment.water_height(body.place.x, body.place.z);
    if body.place.y - kind.bounding_radius > level {
        body.is_wet = false;
        return;
    }
    if !body.is_wet {
        body.is_wet = true;
        let speed = (-body.velocity.y).max(0.0);
        environment.splash(now, index, body, level, speed);
    }
    let count = kind.points.len() as f64;
    let draft = kind.bounding_radius * 0.8;
    let force = kind.mass * GRAVITY * kind.buoyancy / count;
    let mut submerged = 0.0;
    for point in &kind.points {
        let at = body.turned(point.at);
        let depth = clamp01((level - (body.place.y + at.y - point.radius)) / (point.radius * 2.0 + draft));
        if depth > 0.0 {
            submerged += depth / count;
            body.apply_impulse(Vec3::new(0.0, force * depth * TIME_STEP, 0.0), at);
        }
    }
    let [flow_x, flow_z] = environment.flow(body.place.x, body.place.z);
    let carried = 1.0 - js::exp(-TIME_STEP * 2.4 * submerged);
    let calmed = 1.0 - js::exp(-TIME_STEP * 3.4 * submerged);
    body.velocity.x += (flow_x - body.velocity.x) * carried;
    body.velocity.z += (flow_z - body.velocity.z) * carried;
    body.velocity.y -= body.velocity.y * calmed;
    body.spin = body.spin * js::exp(-TIME_STEP * 2.2 * submerged);
    body.still_time = 0.0;
}

/// Двигает тело на подшаг: быстрое не пролетает сквозь стены, плавающее не выходит на берег.
pub(super) fn integrate(index: usize, body: &mut RigidBody, now: Now, environment: &mut impl Environment) {
    let start = body.place;
    let y = start.y + (body.velocity.y + body.push_velocity.y) * TIME_STEP;
    let mut x = start.x + (body.velocity.x + body.push_velocity.x) * TIME_STEP;
    let mut z = start.z + (body.velocity.z + body.push_velocity.z) * TIME_STEP;
    for wall in 0..body.around.walls.len() {
        let [x0, z0, x1, z1] = body.around.walls[wall];
        let (dx, dz) = (x1 - x0, z1 - z0);
        let length = (dx * dx + dz * dz).sqrt();
        if length < 0.02 {
            continue;
        }
        let (nx, nz) = (-dz / length, dx / length);
        let before = (start.x - x0) * nx + (start.z - z0) * nz;
        let after = (x - x0) * nx + (z - z0) * nz;
        if before * after >= 0.0 {
            continue;
        }
        let t = before / (before - after);
        let along = ((start.x + (x - start.x) * t - x0) * dx + (start.z + (z - start.z) * t - z0) * dz) / length;
        if along < 0.0 || along > length {
            continue;
        }
        let side = if before < 0.0 { -1.0 } else { 1.0 };
        let speed = (body.velocity.x * nx + body.velocity.z * nz) * side;
        let margin = f64::min(0.12, body.kind.bounding_radius * 0.5);
        x = start.x + (x - start.x) * t + nx * side * margin;
        z = start.z + (z - start.z) * t + nz * side * margin;
        if speed < 0.0 {
            let at = Vec3::new(x - nx * side * margin, y, z - nz * side * margin);
            let normal = Vec3::new(nx * side, 0.0, nz * side);
            environment.hit(now, body, Impact { body: index, other: None, at, normal, speed: -speed });
            let bounce = -(1.0 + body.kind.restitution) * speed * side;
            body.velocity.x += nx * bounce;
            body.velocity.z += nz * bounce;
        }
    }
    if body.around.is_over_water && !environment.is_water(x, z) && y < 0.02 {
        (x, z) = (start.x, start.z);
        body.velocity.x *= -0.35;
        body.velocity.z *= -0.35;
    }
    body.place = Vec3::new(x, y, z);
    rotate(body);
    body.push_velocity = Vec3::ZERO;
    body.push_spin = Vec3::ZERO;
}

fn rotate(body: &mut RigidBody) {
    let half = (body.spin + body.push_spin).map(|part| part * TIME_STEP / 2.0);
    let [qx, qy, qz, qw] = body.turn;
    let turn = [
        qx + half.x * qw + half.y * qz - half.z * qy,
        qy + half.y * qw + half.z * qx - half.x * qz,
        qz + half.z * qw + half.x * qy - half.y * qx,
        qw - half.x * qx - half.y * qy - half.z * qz,
    ];
    let [x, y, z, w] = turn;
    let scale = 1.0 / (x * x + y * y + z * z + w * w).sqrt();
    body.turn = turn.map(|part| part * scale);
    body.update_rotation();
}

/// Усыпляет тело, пролежавшее полсекунды; при толчее порог движения выше. Улетевшее из мира выключает.
pub(super) fn settle(body: &mut RigidBody, is_crowded: bool) {
    let radius = body.kind.bounding_radius;
    let motion = body.velocity.length_squared() + body.spin.length_squared() * radius * radius;
    if motion < 0.012 || (is_crowded && motion < 0.2) {
        body.still_time += 1.0 / 60.0;
        if body.still_time > 0.55 {
            body.is_awake = false;
            body.velocity = Vec3::ZERO;
            body.spin = Vec3::ZERO;
            body.remember_pose();
        }
    } else {
        body.still_time = 0.0;
    }
    if !(-12.0..400.0).contains(&body.place.y) {
        body.is_present = false;
        body.is_awake = false;
    }
}
