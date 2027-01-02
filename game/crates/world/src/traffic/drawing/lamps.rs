//! Огни машин и искры на проводах: одна сетка на всех.

use std::f64::consts::PI;

use super::pools::COPY_SIZE;
use crate::traffic::models::VehicleKind;

pub const LAMP_CAPACITY: usize = 260;

/// Где у модели огни: половина ширины, нос, корма и высота.
fn lamp_places(kind: VehicleKind) -> [f64; 4] {
    use VehicleKind as Kind;
    match kind {
        Kind::Crossover | Kind::PoliceCrossover => [0.72, 2.2, -2.21, 0.83],
        Kind::Hatchback | Kind::CarSharing => [0.66, 2.0, -1.96, 0.7],
        Kind::Van | Kind::Minibus | Kind::Ambulance => [0.8, 2.68, -2.79, 0.92],
        Kind::PoliceVan => [0.62, 2.14, -2.18, 0.84],
        Kind::Wagon => [0.68, 2.16, -2.34, 0.7],
        Kind::Classic => [0.6, 2.02, -2.02, 0.69],
        Kind::UtilityTruck | Kind::BoxTruck => [0.8, 2.98, -3.35, 0.8],
        Kind::Bus | Kind::Trolleybus => [0.9, 5.8, -5.83, 0.8],
        Kind::TramLead => [0.85, 6.5, -0.05, 0.88],
        Kind::TramTrailer => [0.9, 0.05, -6.5, 0.9],
        Kind::LargeSedan => [0.72, 2.4, -2.42, 0.69],
        Kind::BoxyCrossover => [0.72, 2.12, -2.14, 0.85],
        Kind::OldLargeSedan => [0.74, 2.34, -2.34, 0.7],
        Kind::OldOffroader => [0.6, 1.86, -1.85, 0.77],
        _ => [0.68, 2.17, -2.19, 0.7],
    }
}

/// Машина, у которой горят или видны огни.
pub(super) struct LitVehicle {
    pub kind: VehicleKind,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub width_scale: f64,
    pub length_scale: f64,
    pub flags: u32,
    pub speed: f64,
    pub color_seed: f64,
}

/// Копии огней, по [`COPY_SIZE`] чисел.
pub struct Lamps {
    copies: Vec<f32>,
    count: usize,
    parked_count: usize,
}

impl Lamps {
    pub(super) fn new() -> Self {
        Self { copies: vec![0.0; LAMP_CAPACITY * COPY_SIZE], count: 0, parked_count: 0 }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn copies(&self) -> &[f32] {
        &self.copies[..self.count * COPY_SIZE]
    }

    fn push(&mut self, numbers: [f64; COPY_SIZE]) {
        if self.count >= LAMP_CAPACITY {
            return;
        }
        let at = self.count * COPY_SIZE;
        self.copies[at..at + COPY_SIZE].copy_from_slice(&numbers.map(|number| number as f32));
        self.count += 1;
    }

    pub(super) fn push_lights(&mut self, car: &LitVehicle, origin: [f64; 2]) {
        let [side, front, rear, height] = lamp_places(car.kind);
        self.push([
            car.x - origin[0],
            car.height,
            -(car.y - origin[1]),
            PI - car.yaw,
            side * car.width_scale,
            front * car.length_scale,
            rear * car.length_scale,
            height,
            f64::from(car.flags),
            car.speed,
            car.color_seed,
            0.0,
        ]);
    }

    /// Искра возраста от 0 до 1.
    pub(super) fn push_spark(&mut self, [x, y, height]: [f64; 3], age: f64, seed: f64, origin: [f64; 2]) {
        if age < 1.0 {
            self.push([x - origin[0], height, -(y - origin[1]), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, age, (seed % 9.7) + 0.31, 1.0]);
        }
    }

    pub(super) fn clear(&mut self) {
        self.count = 0;
    }

    pub(super) fn keep_parked(&mut self) {
        self.parked_count = self.count;
    }

    pub(super) fn restore_parked(&mut self) {
        self.count = self.parked_count;
    }
}
