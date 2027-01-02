use std::ops::{Deref, DerefMut};

use shared::driving::drive::DrivenCar;

pub const CAR_TOP_SPEED: f64 = 50.0;

/// Машина игрока: езда, место, качание кузова и уклон дороги.
#[derive(Clone, Debug, Default)]
pub struct CarState {
    pub drive: DrivenCar,
    pub x: f64,
    pub y: f64,
    /// Высота земли под машиной.
    pub ground: f64,
    /// Куда водитель повернул голову.
    pub look: f64,
    /// Кузов: наклон вперёд, крен, высота, рядом скорость каждого.
    pub pitch: f64,
    pub pitch_speed: f64,
    pub roll: f64,
    pub roll_speed: f64,
    pub heave: f64,
    pub heave_speed: f64,
    pub slope_pitch: f64,
    pub slope_roll: f64,
    /// Сколько раз машину переставили.
    pub placement: u32,
}

impl CarState {
    /// Стоит на дороге с мотором на холостых.
    pub fn new() -> Self {
        Self { drive: DrivenCar { rpm: 900.0, gear: 1, ..DrivenCar::default() }, ground: 0.15, ..Self::default() }
    }
}

impl Deref for CarState {
    type Target = DrivenCar;

    fn deref(&self) -> &DrivenCar {
        &self.drive
    }
}

impl DerefMut for CarState {
    fn deref_mut(&mut self) -> &mut DrivenCar {
        &mut self.drive
    }
}
