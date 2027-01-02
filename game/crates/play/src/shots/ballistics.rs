use std::f64::consts::PI;

use shared::js;
use shared::math::{Vec2, Vec3};

use super::{ShotMap, Target};
use crate::weapon::catalog::v;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Stone,
    Metal,
    Water,
    Ground,
    Prop,
    Person,
}

/// Номер предмета в физике города.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BodyId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LooseThing {
    pub id: BodyId,
    /// В осях сцены.
    pub place: Vec3,
    pub inverse_mass: f64,
    pub radius: f64,
}

/// Машина, место в осях города.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidCar {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub is_bus: bool,
    /// Высота колёс, если машина чужого игрока: своя стоит на земле.
    pub remote_height: Option<f64>,
}

/// Куда попал луч.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// `None`: ни во что.
    pub surface: Option<Surface>,
    pub distance: f64,
    pub point: Vec3,
    pub body: Option<LooseThing>,
    pub target: Option<Target>,
}

/// Как пускать луч.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trace {
    pub range: f64,
    /// Замечать людей и незакреплённые предметы.
    pub sees_people: bool,
    /// Сколько метров от начала луча заведомо пусто.
    pub start: f64,
}

pub const RANGE: f64 = 350.0;

impl Default for Trace {
    fn default() -> Self {
        Self { range: RANGE, sees_people: true, start: 0.0 }
    }
}

const FIRST_STEP: f64 = 0.3;
const CAR_HEIGHT: f64 = 1.45;
const CAR: [f64; 3] = [2.2, 0.9, CAR_HEIGHT];
const BUS: [f64; 3] = [5.9, 1.3, 3.0];
const NORMAL_RAYS: u32 = 24;

fn is_inside_car(car: &SolidCar, x: f64, y: f64, height: f64) -> bool {
    let (dx, dy) = (x - car.x, y - car.y);
    let (s, c) = (js::sin(car.yaw), js::cos(car.yaw));
    let [length, width, tall] = if car.is_bus { BUS } else { CAR };
    let above = height - car.remote_height.unwrap_or(0.0);
    if car.remote_height.is_some() && above < 0.0 {
        return false;
    }
    above < tall && (dx * s + dy * c).abs() < length && (dx * c - dy * s).abs() < width
}

/// Идёт вдоль луча шагами, а найдя поверхность, уточняет место делением пополам.
fn march(surface_along: impl Fn(f64) -> Option<Surface>, range: f64, start: f64) -> (Option<Surface>, f64) {
    let (mut t, mut last) = (start + FIRST_STEP, start);
    while t < range {
        if let Some(mut surface) = surface_along(t) {
            let (mut near, mut far) = (last, t);
            for _ in 0..7 {
                let middle = (near + far) / 2.0;
                if let Some(found) = surface_along(middle) {
                    (far, surface) = (middle, found);
                } else {
                    near = middle;
                }
            }
            return (Some(surface), near);
        }
        last = t;
        t += if t < 40.0 { 0.2 } else { 0.5 };
    }
    (None, range)
}

fn find_thing(things: Vec<LooseThing>, from: Vec3, dir: Vec3, limit: f64) -> Option<(LooseThing, f64)> {
    let mut best: Option<(LooseThing, f64)> = None;
    for thing in things {
        let offset = thing.place - from;
        let along = offset.x * dir.x + offset.y * dir.y + offset.z * dir.z;
        if along < 0.3 || along > best.map_or(limit, |(_, distance)| distance) {
            continue;
        }
        let missed = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z - along * along;
        let radius = js::max(0.12, thing.radius * 0.7);
        if missed < radius * radius {
            best = Some((thing, along));
        }
    }
    best
}

fn solid_at<Map: ShotMap + ?Sized>(map: &Map, x: f64, y: f64, height: f64) -> Option<Surface> {
    let roof = map.roof(x, y);
    if roof > height || (roof <= 0.0 && height < 14.0 && map.is_solid(x, y)) {
        return Some(Surface::Stone);
    }
    (height < CAR_HEIGHT && map.push_off_cars(x, y) != [x, y]).then_some(Surface::Metal)
}

fn surface_at<Map: ShotMap + ?Sized>(map: &Map, x: f64, y: f64, height: f64, cars: &[SolidCar]) -> Option<Surface> {
    if height <= map.ground(x, y, Some(height + 1.0)).unwrap_or_else(|| map.water_level()) {
        return Some(if map.has_water(x, y) && height < 0.0 { Surface::Water } else { Surface::Ground });
    }
    if cars.iter().any(|car| is_inside_car(car, x, y, height)) { Some(Surface::Metal) } else { solid_at(map, x, y, height) }
}

/// Куда попадает луч.
pub fn trace<Map: ShotMap + ?Sized>(map: &Map, from: Vec3, dir: Vec3, options: Trace) -> Hit {
    let mut cars = map.cars();
    cars.retain(|car| js::hypot(&[car.x - from.x, car.y + from.z]) < RANGE);
    let along = |distance: f64| from + dir * distance;
    let look = |distance: f64| {
        let Vec3 { x, y: height, z } = along(distance);
        surface_at(map, x, -z, height, &cars)
    };
    let (surface, distance) = march(look, options.range, options.start);
    let plain = Hit { surface, distance, point: along(distance), body: None, target: None };
    if !options.sees_people {
        return plain;
    }
    let person = map.find_person(from, dir, distance);
    if let Some((thing, near)) = find_thing(map.things(), from, dir, person.map_or(distance, |(_, near)| near)) {
        let point = along(js::max(0.0, near - thing.radius * 0.5));
        return Hit { surface: Some(Surface::Prop), distance: near, point, body: Some(thing), target: None };
    }
    person.map_or(plain, |(target, near)| Hit {
        surface: Some(Surface::Person),
        distance: near,
        point: along(near),
        body: None,
        target: Some(target),
    })
}

/// Стена ли в этой точке сцены.
pub fn is_stone<Map: ShotMap + ?Sized>(map: &Map, Vec3 { x, y: height, z }: Vec3) -> bool {
    solid_at(map, x, -z, height) == Some(Surface::Stone)
}

/// Куда смотрит стена рядом с этой точкой: x и z. `None`: стены рядом нет или точка в щели.
pub fn wall_normal<Map: ShotMap + ?Sized>(map: &Map, Vec3 { x, y: height, z }: Vec3) -> Option<Vec2> {
    let mut sum = Vec2::ZERO;
    for i in 0..NORMAL_RAYS {
        let angle = (f64::from(i) * PI) / 12.0;
        let (s, c) = (js::sin(angle), js::cos(angle));
        if solid_at(map, x + s * 0.4, -(z + c * 0.4), height).is_none() {
            sum = Vec2::new(sum.x + s, sum.y + c);
        }
    }
    let length = js::hypot(&[sum.x, sum.y]);
    (length > 1.0).then(|| sum.map(|value| value / length))
}

/// Точка чуть перед поверхностью, в которую попал луч.
pub(super) fn before(point: Vec3, dir: Vec3, by: f64) -> Vec3 {
    v(point.x - dir.x * by, point.y - dir.y * by, point.z - dir.z * by)
}
