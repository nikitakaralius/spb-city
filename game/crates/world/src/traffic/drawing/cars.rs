//! Машины: едущие, брошенные и стоящие у тротуаров.

use std::f64::consts::PI;

use shared::city::Road;
use shared::js::{clamp, cos, sin};

use super::frame::DrawFrame;
use super::lamps::LitVehicle;
use super::look::{CarLook, Motion};
use super::pools::VehicleCopy;
use crate::traffic::cars::TrafficCar;
use crate::traffic::models::VehicleKind;
use crate::traffic::street::random_car_model;
use crate::traffic::streets::Streets;

/// Стоянки плитки: её начало и по четыре числа на машину (место, поворот, цвет; от единицы: стоит на тротуаре).
#[derive(Clone, Copy, Debug)]
pub struct ParkedTile<'a> {
    pub origin: [f64; 2],
    pub cars: &'a [f32],
}

/// Автобус потока.
#[derive(Clone, Copy, Debug)]
pub struct BusRoute<'a> {
    pub id: u32,
    pub road: &'a Road,
}

/// Машина глазами отрисовки.
#[derive(Clone, Copy, Debug)]
pub struct DrawnCar<'a> {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub speed: f64,
    pub kind: VehicleKind,
    pub color_seed: f64,
    /// Рост, длина и ширина против обычных.
    pub scale: [f64; 3],
    pub is_body_hidden: bool,
    /// Огни битами, ноль: погашены.
    pub lights: u32,
    pub bus: Option<BusRoute<'a>>,
}

/// В какую сторону мигать: по повороту на перекрёстке, иначе по смене полосы.
pub(super) fn turn_side(streets: &Streets, car: &TrafficCar) -> f64 {
    let junction = car.next_junction.as_ref().filter(|junction| junction.distance < 38.0);
    let side = match &streets.path(car.path).connector {
        Some(connector) => connector.turn,
        None => junction.map_or(0.0, |junction| junction.turn),
    };
    if side != 0.0 {
        side
    } else if car.shift_speed > 0.25 || car.bus_stop.is_some() {
        -1.0
    } else if car.shift_speed < -0.25 {
        1.0
    } else {
        0.0
    }
}

impl DrawnCar<'_> {
    pub(super) fn motion(&self, turn_side: f64) -> Motion {
        Motion { x: self.x, y: self.y, yaw: self.yaw, speed: self.speed, is_bus: self.bus.is_some(), turn_side }
    }
}

impl DrawFrame<'_> {
    pub fn push_car(&mut self, car: &DrawnCar<'_>, look: &mut CarLook, is_driving: bool) {
        let distance = self.distance(car.x, car.y);
        let [tall, long, wide] = car.scale;
        let scale = (0.97 + ((car.color_seed * 61.7) % 1.0) * 0.06) * tall;
        let height = car.z + 0.05;
        if !car.is_body_hidden {
            let has_lights = is_driving || car.lights != 0;
            self.push(&VehicleCopy {
                kind: car.kind,
                x: car.x,
                y: car.y,
                height: height + clamp(look.sway[4], -0.05, 0.04),
                yaw: car.yaw,
                scale: [scale * wide, scale, scale * long],
                paint: look.wheels.pack(car.x, car.y, car.yaw, car.color_seed),
                steer: if is_driving { -look.steer_angle } else { 0.0 },
                pitch: look.sway[0] - car.pitch,
                lean: -look.sway[2],
                lights: if has_lights { car.lights } else { self.snow_on_roof() },
                distance,
                detail_distance: self.distances.near,
            });
        }
        self.push_lights(&LitVehicle {
            kind: car.kind,
            x: car.x,
            y: car.y,
            height,
            yaw: car.yaw,
            width_scale: scale * wide,
            length_scale: scale * long,
            flags: car.lights,
            speed: car.speed,
            color_seed: car.color_seed,
        });
    }

    /// Зимой на стоящих машинах лежит снег.
    pub fn snow_on_roof(&self) -> u32 {
        if self.is_winter { 18 } else { 0 }
    }

    /// Стоящие у тротуаров машины вокруг игрока, кроме тех, что далеко за спиной.
    pub fn push_parked_tile(&mut self, tile: ParkedTile<'_>, quality: usize) {
        let range = if self.is_weak { 130.0 } else { [300.0, 650.0, 1100.0][quality] };
        let (sin_view, cos_view) = (sin(self.viewer.yaw), cos(self.viewer.yaw));
        let [tile_x, tile_y] = tile.origin;
        if (tile_x + 250.0 - self.viewer.x).abs() > range + 250.0 || (tile_y + 250.0 - self.viewer.y).abs() > range + 250.0 {
            return;
        }
        for car in tile.cars.as_chunks::<4>().0 {
            let [x, y, turn, code] = car.map(f64::from);
            let (x, y) = (tile_x + x, tile_y - y);
            let (dx, dy) = (x - self.viewer.x, y - self.viewer.y);
            let distance = self.distance(x, y);
            let ahead = dx * sin_view + dy * cos_view;
            let aside = (dx * cos_view - dy * sin_view).abs();
            if distance <= range * range && (distance <= 3600.0 || ahead >= aside * 0.35 - 25.0) {
                self.push_parked_car([x, y], turn, code, distance);
            }
        }
    }

    /// Вид, рост и поворот колёс выводятся из одного числа.
    fn push_parked_car(&mut self, [x, y]: [f64; 2], turn: f64, code: f64, distance: f64) {
        let seed = code % 1.0;
        let kind = random_car_model(seed);
        let scale = 0.97 + ((seed * 61.7) % 1.0) * 0.06;
        let steer = (((seed * 913.0) % 1.0) - 0.5) * if (seed * 77.0) % 1.0 > 0.6 { 0.7 } else { 0.1 };
        let height = if code >= 1.0 { 0.17 } else { 0.03 };
        let yaw = PI - turn;
        self.push(&VehicleCopy {
            kind,
            x,
            y,
            height,
            yaw,
            scale: [scale; 3],
            paint: seed,
            steer,
            pitch: 0.0,
            lean: 0.0,
            lights: self.snow_on_roof(),
            distance,
            detail_distance: self.distances.near,
        });
        if distance < 6400.0 && self.lamps.count() < 150 {
            let (width_scale, length_scale) = (scale, scale);
            self.push_lights(&LitVehicle { kind, x, y, height, yaw, width_scale, length_scale, flags: 0, speed: 0.0, color_seed: seed });
        }
    }
}
