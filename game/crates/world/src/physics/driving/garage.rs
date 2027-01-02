use std::f64::consts::PI;

use shared::driving::drive::DrivenCar;
use shared::driving::vehicles::{Drivetrain, VehicleProfile, vehicles};

use crate::physics::standing::BodyScale;

/// На сколько повернулись колёса.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WheelSpin {
    pub front: f64,
    pub rear: f64,
}

/// Чем кончилась смена машины.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewVehicle {
    Same,
    /// Машину надо поставить заново: другой кузов.
    Changed,
    SharedCabin,
    NoRoom,
}

impl NewVehicle {
    /// Что сказать игроку, когда сменить не вышло.
    pub const fn refusal(self) -> Option<&'static str> {
        match self {
            Self::Same | Self::Changed => None,
            Self::SharedCabin => Some("Выйдите из общей машины перед сменой модели"),
            Self::NoRoom => Some("Для смены машины нужно больше места"),
        }
    }
}

/// Какая машина у игрока и как крутятся её колёса.
#[derive(Clone, Copy, Debug)]
pub struct Garage {
    pub profile: &'static VehicleProfile,
    pub spin: WheelSpin,
}

impl Default for Garage {
    fn default() -> Self {
        Self { profile: &vehicles()[0], spin: WheelSpin::default() }
    }
}

impl Garage {
    /// Номер машины в гараже.
    pub fn model(&self) -> usize {
        vehicles().iter().position(|vehicle| vehicle.id == self.profile.id).unwrap_or(0)
    }

    /// Берёт машину без вопросов: её место уже выбрал сервер.
    pub fn take(&mut self, model: usize) -> bool {
        let Some(vehicle) = vehicles().get(model) else { return false };
        self.profile = vehicle;
        true
    }

    /// Меняет машину. `is_blocked` отвечает, упрётся ли новый кузов там, где стоит нынешний.
    pub fn select(
        &mut self,
        next: &'static VehicleProfile,
        is_cabin_shared: bool,
        is_blocked: impl FnOnce(&VehicleProfile) -> bool,
    ) -> NewVehicle {
        if next.id == self.profile.id {
            return NewVehicle::Same;
        }
        if is_cabin_shared {
            return NewVehicle::SharedCabin;
        }
        if is_blocked(next) {
            return NewVehicle::NoRoom;
        }
        self.profile = next;
        NewVehicle::Changed
    }

    /// Размер стоящей машины под выбранный кузов.
    pub fn exterior(&self, color_seed: f64) -> BodyScale {
        let classic = &vehicles()[0];
        BodyScale {
            height: Some(1.0 / (0.97 + color_seed * 61.7 % 1.0 * 0.06)),
            width: Some(self.profile.width / classic.width),
            length: Some(self.profile.length() / classic.length()),
        }
    }

    /// Катит колёса. `slipping`: как буксуют ведущие.
    pub fn step(&mut self, car: &DrivenCar, slipping: f64, dt: f64) {
        let roll = car.speed * dt / self.profile.wheel_radius;
        let slip = slipping * dt * 30.0 * if car.gear < 0 { -1.0 } else { 1.0 };
        let (front, rear) = if self.profile.drivetrain == Drivetrain::Front { (slip, 0.0) } else { (0.0, slip) };
        self.spin.front = (self.spin.front + roll + front) % (2.0 * PI);
        if !car.is_handbrake_on {
            self.spin.rear = (self.spin.rear + roll + rear) % (2.0 * PI);
        }
    }

    pub fn reset(&mut self) {
        self.spin = WheelSpin::default();
    }
}
