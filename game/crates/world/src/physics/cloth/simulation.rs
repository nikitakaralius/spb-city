//! Движение полотен: ветер, нити между точками и люди, которые проходят насквозь.

use shared::js;
use shared::math::clamp;

use super::ClothFrame;
use super::parts::{Mount, Pin, Sheet};
use crate::weather::Gust;

const STEP: f64 = 1.0 / 60.0;
const MAX_COLLIDERS: usize = 10;
const DAMPING: f64 = 0.988;

/// Шар, который ткань огибает.
#[derive(Clone, Copy, Debug)]
pub(super) struct Collider {
    center: [f64; 3],
    radius: f64,
}

/// Игрок и летящие предметы.
pub(super) fn colliders(frame: &ClothFrame) -> Vec<Collider> {
    let player = &frame.player;
    let walker = [0.35, 0.95, 1.5].map(|height| Collider { center: [player.x, player.eyes - 1.72 + height, -player.y], radius: 0.36 });
    let is_walking = frame.mode == shared::motion::PlayerMode::Walk;
    let thrown = frame.bodies.iter().filter(|body| {
        body.is_active() && body.velocity.x * body.velocity.x + body.velocity.z * body.velocity.z > 1.0 && body.kind.mass < 30.0
    });
    let thrown = thrown.map(|body| Collider { center: body.place.to_array(), radius: body.kind.bounding_radius * 0.8 + 0.04 });
    walker.into_iter().filter(|_| is_walking).chain(thrown).take(MAX_COLLIDERS).collect()
}

fn wide(point: [f32; 3]) -> [f64; 3] {
    point.map(f64::from)
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Сдвигает точку: сумма считается в f64, хранится f32.
fn shift(point: &mut [f32; 3], by: [f64; 3]) {
    for (to, by) in point.iter_mut().zip(by) {
        *to = (f64::from(*to) + by) as f32;
    }
}

/// Соседи точки по ряду и по столбцу; у края это она сама.
pub(super) fn neighbours(sheet: &Sheet, i: usize, j: usize) -> [[f64; 3]; 2] {
    let index = j * sheet.columns + i;
    let left = if i > 0 { index - 1 } else { index };
    let right = if i < sheet.columns - 1 { index + 1 } else { index };
    let up = if j > 0 { index - sheet.columns } else { index };
    let down = if j < sheet.rows - 1 { index + sheet.columns } else { index };
    let at = |index: usize| wide(sheet.points[index]);
    [minus(at(right), at(left)), minus(at(down), at(up))]
}

pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Насколько верёвка провисла и качнулась в закреплённой точке.
fn pinned_offset(sheet: &Sheet, column: usize, point: [f32; 3], mount: Mount, wind: Gust, time: f64) -> [f64; 3] {
    match mount {
        Mount::Laundry { at, heading } => {
            let (sin, cos) = (js::sin(heading), js::cos(heading));
            let along = ((f64::from(point[0]) - at[0]) * sin - (f64::from(point[2]) + at[1]) * cos) / 2.5;
            let sag = js::max(0.0, 1.0 - along * along);
            let sway = js::sin(time * 2.3 + along) * 0.03 * (1.0 + wind.gust * 3.0) + wind.speed * 0.006;
            [cos * sway * sag * 0.6 + wind.x * 0.008 * sag, -0.16 * sag, sin * sway * sag * 0.6 + -wind.y * 0.008 * sag]
        }
        Mount::Banner { .. } => {
            let s = (column as f64 / (sheet.columns - 1) as f64) * 2.0 - 1.0;
            [0.0, -0.12 * (1.0 - s * s), 0.0]
        }
    }
}

fn move_points(sheet: &mut Sheet, mount: Mount, wetness: f64, wind: Gust, time: f64) {
    let (wind_x, wind_z) = (wind.x, -wind.y);
    let drag = if matches!(mount, Mount::Banner { .. }) { 0.1 } else { 0.17 };
    let response = drag / (1.0 + wetness * 0.5);
    for row in 0..sheet.rows {
        for column in 0..sheet.columns {
            let index = row * sheet.columns + column;
            let (i, j) = (column as f64, row as f64);
            let rest = wide(sheet.rest[index]);
            if sheet.pins[index] == Pin::Fixed {
                let offset = pinned_offset(sheet, column, sheet.points[index], mount, wind, time);
                let place = [0, 1, 2].map(|axis| (rest[axis] + offset[axis]) as f32);
                sheet.points[index] = place;
                sheet.previous[index] = place;
                continue;
            }
            let [along, across] = neighbours(sheet, column, row);
            let normal = cross(along, across);
            let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt() + 1e-9;
            let [nx, ny, nz] = normal.map(|part| part / length);
            let point = wide(sheet.points[index]);
            let [x, y, z] = point;
            let moved = minus(point, wide(sheet.previous[index]));
            let velocity = moved.map(|part| part / STEP);
            let flutter = js::sin(time * 7.3 + x * 2.1 + z * 1.7 + j * 0.5) * 0.33
                + js::sin(time * 12.1 - i * 1.1 + y * 3.0) * 0.2
                + js::sin(time * 5.7 - j * 1.5 + i * 1.9) * 0.55;
            let flow_x = wind_x * (1.0 + flutter * 0.5) + wind_z * flutter * 0.55 - velocity[0];
            let flow_y = wind.speed * flutter * 0.35 - velocity[1];
            let flow_z = wind_z * (1.0 + flutter * 0.5) - wind_x * flutter * 0.55 - velocity[2];
            let head_on = flow_x * nx + flow_y * ny + flow_z * nz;
            let pressure = ((clamp(head_on * head_on.abs() * 0.62, -260.0, 260.0) * response) / 0.1) * 1.15;
            let force = [pressure * nx + flow_x * 0.55, pressure * ny - 9.8, pressure * nz + flow_z * 0.55];
            sheet.previous[index] = sheet.points[index];
            shift(&mut sheet.points[index], [0, 1, 2].map(|axis| moved[axis] * DAMPING + force[axis] * STEP * STEP));
            if sheet.pins[index] == Pin::Pulled {
                let now = wide(sheet.points[index]);
                shift(&mut sheet.points[index], minus(rest, now).map(|part| part * 0.5));
            }
        }
    }
}

/// Сводит две точки к длине нити; закреплённая не двигается.
fn satisfy_link(sheet: &mut Sheet, a: usize, b: usize, rest_length: f64) {
    let (is_a_fixed, is_b_fixed) = (sheet.pins[a] == Pin::Fixed, sheet.pins[b] == Pin::Fixed);
    if is_a_fixed && is_b_fixed {
        return;
    }
    let delta = minus(wide(sheet.points[b]), wide(sheet.points[a]));
    let distance = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt() + 0.000001;
    let correction = ((distance - rest_length) / distance) * if is_a_fixed || is_b_fixed { 1.0 } else { 0.5 };
    let by = delta.map(|part| part * correction);
    if !is_a_fixed {
        shift(&mut sheet.points[a], by);
    }
    if !is_b_fixed {
        shift(&mut sheet.points[b], by.map(|part| -part));
    }
}

fn satisfy_links(sheet: &mut Sheet, with_diagonals: bool) {
    let (columns, rows) = (sheet.columns, sheet.rows);
    let (across, down) = (sheet.column_spacing, sheet.row_spacing);
    let diagonal = (across * across + down * down).sqrt();
    for j in 0..rows {
        for i in 0..columns {
            let index = j * columns + i;
            if i < columns - 1 {
                satisfy_link(sheet, index, index + 1, across);
            }
            if j < rows - 1 {
                satisfy_link(sheet, index, index + columns, down);
            }
            if with_diagonals && i < columns - 1 && j < rows - 1 {
                satisfy_link(sheet, index, index + columns + 1, diagonal);
                satisfy_link(sheet, index + 1, index + columns, diagonal);
            }
        }
    }
}

fn push_out(sheet: &mut Sheet, origin: [f64; 3], colliders: &[Collider]) {
    for Collider { center, radius } in colliders {
        if (center[0] - origin[0]).abs() > 4.0 || (center[2] - origin[2]).abs() > 4.0 {
            continue;
        }
        for (point, pin) in sheet.points.iter_mut().zip(&sheet.pins) {
            if *pin == Pin::Fixed {
                continue;
            }
            let away = minus(wide(*point), *center);
            let distance_sq = away[0] * away[0] + away[1] * away[1] + away[2] * away[2];
            if distance_sq < radius * radius && distance_sq > 0.000001 {
                let push = radius / distance_sq.sqrt() - 1.0;
                shift(point, away.map(|part| part * push));
            }
        }
    }
}

/// Один шаг полотна в 1/60 секунды. Возвращает ветер, который его двигал.
pub(super) fn step_sheet(sheet: &mut Sheet, mount: Mount, frame: &ClothFrame, time: f64, colliders: &[Collider]) -> Gust {
    let origin = wide(sheet.points[0]);
    let wind = frame.street.wind(origin[0], -origin[2], time);
    move_points(sheet, mount, frame.wetness, wind, time);
    for iteration in 0..5 {
        satisfy_links(sheet, iteration % 2 == 1);
        push_out(sheet, origin, colliders);
    }
    wind
}
