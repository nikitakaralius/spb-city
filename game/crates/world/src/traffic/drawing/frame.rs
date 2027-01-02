//! Общее для всех, кого рисуют в этом кадре.

use super::lamps::{Lamps, LitVehicle};
use super::pools::{VehicleCopy, VehiclePools, ViewDistances};
use crate::traffic::cars::Viewer;

pub(super) struct DrawFrame<'a> {
    pub dt: f64,
    pub viewer: Viewer,
    /// Откуда отсчитаны места копий.
    pub origin: [f64; 2],
    pub is_weak: bool,
    pub is_winter: bool,
    pub distances: ViewDistances,
    /// Насколько всё дальше для того, кто смотрит с высоты.
    pub altitude_penalty: f64,
    pub pools: &'a mut VehiclePools,
    pub lamps: &'a mut Lamps,
}

impl DrawFrame<'_> {
    /// Квадрат расстояния до игрока с поправкой на высоту.
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.viewer.x, y - self.viewer.y);
        dx * dx + dy * dy + self.altitude_penalty
    }

    pub fn push(&mut self, copy: &VehicleCopy) {
        self.pools.push(copy, self.origin, &self.distances, self.is_weak);
    }

    pub fn push_lights(&mut self, car: &LitVehicle) {
        self.lamps.push_lights(car, self.origin);
    }

    pub fn push_spark(&mut self, at: [f64; 3], age: f64, seed: f64) {
        self.lamps.push_spark(at, age, seed, self.origin);
    }
}
