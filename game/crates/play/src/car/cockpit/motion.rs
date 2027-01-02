//! Подвижное в салоне: руль, стрелки, рычаг, ёлочка, лампочки, зеркало и дворники.

use shared::js::{cos, max, min, sin};
use shared::math::{Mat4, Vec3, clamp};

use super::build::{GAUGES, INSTRUMENT_PANEL, INSTRUMENT_PANEL_TILT, Part, REAR_MIRROR, STEERING_WHEEL, STEERING_WHEEL_TILT};
use crate::car::TurnSignal;
use world::physics::driving::CarState;

pub(super) const WIPERS: [[f64; 3]; 2] = [[-0.3, 0.913, -0.7], [0.2, 0.913, -0.7]];
const WINDSHIELD_TILT: f64 = 0.875;
/// Сколько секунд сохнет стекло.
const DRYING: f64 = 25.0;

/// Что вокруг машины: небо и ночь.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CockpitWeather {
    pub pouring: f64,
    pub snowfall: f64,
    pub night: f64,
    /// Часы шейдеров, по ним мигает поворотник.
    pub time: f64,
}

/// Машина потока, которую можно увидеть в зеркале.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MirrorCar {
    pub x: f64,
    pub y: f64,
    pub color_seed: f64,
    pub is_bus: bool,
}

/// Числа салона на один кадр.
#[derive(Clone, Debug)]
pub struct CockpitPose {
    /// Матрица каждой детали от камеры, в порядке [`Part`].
    pub parts: [Mat4; 10],
    /// Подсветка, горящие лампочки, ноль и высота дороги.
    pub lights: [f64; 4],
    /// Вбок, назад, краска и ширина; ширина ноль: машины нет.
    pub mirror_cars: [[f64; 4]; 3],
    /// Часы салона, 600 секунд по кругу.
    pub time: f64,
    pub speed: f64,
    /// Капли на стекле; пусто: стекло сухое.
    pub rain: Option<[f64; 4]>,
}

/// Пружина ёлочки: угол и его скорость.
#[derive(Clone, Copy, Debug, Default)]
struct Swing {
    angle: f64,
    speed: f64,
}

impl Swing {
    fn step(&mut self, rest: f64, step: f64) {
        self.speed += (-(self.angle - rest) * 85.0 - self.speed * 2.2) * step;
        self.angle += self.speed * step;
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Wipers {
    amount: f64,
    period: f64,
    time: f64,
    drying: f64,
}

impl Wipers {
    /// Угол щёток.
    fn step(&mut self, weather: &CockpitWeather, dt: f64) -> f64 {
        self.amount = max(weather.pouring, weather.snowfall * 0.6);
        let is_raining = self.amount > 0.02;
        self.period = if self.amount > 0.6 { 1.05 } else { 1.6 };
        if is_raining || self.time > 0.0 {
            self.time += dt;
            if self.time >= self.period {
                self.time = if is_raining { self.time % self.period } else { 0.0 };
            }
            if !is_raining && self.time < dt * 1.5 {
                self.time = 0.0;
            }
        }
        let phase = (self.time / self.period) * 2.0;
        let swing = if phase < 1.0 { phase } else { 2.0 - phase };
        swing * swing * (3.0 - 2.0 * swing) * 1.95
    }

    /// Время щётки, её период и сколько капель.
    fn wet_glass(&mut self, dt: f64) -> Option<[f64; 4]> {
        let is_wet = self.amount > 0.03;
        if !is_wet && self.drying <= 0.0 {
            return None;
        }
        self.drying = if is_wet { DRYING } else { self.drying - dt };
        let drops = if is_wet { 0.35 + 0.65 * self.amount } else { (0.35 * self.drying) / DRYING };
        Some([if self.time > 0.0 { self.time } else { -1.0 }, self.period, drops, 0.0])
    }
}

/// Память салона между кадрами.
#[derive(Clone, Debug, Default)]
pub struct CockpitMotion {
    freshener: Swing,
    freshener_side: Swing,
    kmh: f64,
    rpm: f64,
    time: f64,
    is_blink_on: bool,
    mirror_timer: f64,
    mirror_cars: [[f64; 4]; 3],
    wipers: Wipers,
}

fn joint(body: &Mat4, pivot: [f64; 3], tilt: f64, spin: f64) -> Mat4 {
    *body * Mat4::translation(pivot[0], pivot[1], pivot[2]) * Mat4::rotation_x(tilt) * Mat4::rotation_z(spin)
}

impl CockpitMotion {
    fn turn_wheel_and_needles(&mut self, pose: &mut [Mat4; 10], car: &CarState, dt: f64) {
        let body = pose[0];
        self.kmh += (car.speed.abs() * 3.6 - self.kmh) * min(1.0, dt * 8.0);
        self.rpm += (car.drive.rpm - self.rpm) * min(1.0, dt * 12.0);
        pose[Part::Wheel as usize] = joint(&body, STEERING_WHEEL, -STEERING_WHEEL_TILT, -car.steer_angle * 7.5);
        let (sin_tilt, cos_tilt) = (sin(INSTRUMENT_PANEL_TILT), cos(INSTRUMENT_PANEL_TILT));
        let share = [min(self.kmh, 180.0) / 180.0, self.rpm / 8000.0];
        let tremble = [0.0, sin(self.time * 31.0) * 0.004];
        for needle in 0..2 {
            let [x, y, _] = GAUGES[needle];
            let pivot = [INSTRUMENT_PANEL[0] + x, INSTRUMENT_PANEL[1] + y * cos_tilt, INSTRUMENT_PANEL[2] - y * sin_tilt];
            let spin = 2.25 - 4.5 * share[needle] + tremble[needle];
            pose[Part::SpeedNeedle as usize + needle] = joint(&body, pivot, -INSTRUMENT_PANEL_TILT, spin);
        }
    }

    fn move_gear_lever(&self, pose: &mut [Mat4; 10], car: &CarState) {
        let gear = car.drive.gear;
        let column = if gear < 0 { 1 } else { (gear - 1) / 2 };
        let row = if gear < 0 || (gear - 1) % 2 != 0 { 1.0 } else { -1.0 };
        let blend = if car.drive.shift_time > 0.0 { 0.35 } else { 1.0 };
        let tilt = row * 0.13 * blend + sin(self.time * 23.0) * 0.004;
        pose[Part::GearLever as usize] = joint(&pose[0], [0.0, 0.53, -0.12], tilt, -f64::from(column - 1) * 0.09);
    }

    fn swing_freshener(&mut self, pose: &mut [Mat4; 10], car: &CarState, dt: f64) {
        for _ in 0..3 {
            self.freshener.step(clamp(car.forward_acceleration * 0.09, -0.6, 0.6), dt / 3.0);
            self.freshener_side.step(-clamp(car.yaw_rate * car.speed * 0.09, -0.7, 0.7), dt / 3.0);
        }
        let pivot = [REAR_MIRROR[0], REAR_MIRROR[1] - 0.03, REAR_MIRROR[2] - 0.012];
        pose[Part::Freshener as usize] = joint(&pose[0], pivot, self.freshener.angle, self.freshener_side.angle);
    }

    /// Лампочки на щитке. Второе: поворотник щёлкнул, загорелся он или погас.
    fn light_dashboard(&mut self, car: &CarState, signal: TurnSignal, weather: &CockpitWeather) -> ([f64; 4], Option<bool>) {
        let is_on = (weather.time * 1.45) % 1.0 < 0.5;
        let side = match signal {
            TurnSignal::Off => 0.0,
            TurnSignal::Left => 1.0,
            TurnSignal::Right => 2.0,
        };
        let clicked = (side > 0.0 && is_on != self.is_blink_on).then_some(is_on);
        self.is_blink_on = clicked.unwrap_or(self.is_blink_on);
        let lamps = if is_on { side } else { 0.0 } + if car.is_handbrake_on { 4.0 } else { 0.0 };
        ([clamp(weather.night * 1.6, 0.0, 1.0), lamps, 0.0, car.ground], clicked)
    }

    fn find_cars_behind(&mut self, car: &CarState, cars: impl Iterator<Item = MirrorCar>, dt: f64) {
        self.mirror_timer -= dt;
        if self.mirror_timer >= 0.0 {
            return;
        }
        self.mirror_timer = 0.05;
        let (sin, cos) = (sin(car.heading), cos(car.heading));
        let seen = cars.filter_map(|other| {
            let (dx, dy) = (other.x - car.x, other.y - car.y);
            let behind = -(dx * sin + dy * cos);
            let sideways = dx * cos - dy * sin;
            let is_seen = (4.0..=70.0).contains(&behind) && sideways.abs() <= 9.0;
            is_seen.then_some([sideways, behind - 2.0, other.color_seed, if other.is_bus { 1.25 } else { 0.86 }])
        });
        self.mirror_cars.iter_mut().for_each(|slot| slot[3] = 0.0);
        for (slot, other) in self.mirror_cars.iter_mut().zip(seen) {
            *slot = other;
        }
    }

    /// `body` место кузова в сцене, `camera` глаз кадра. Второе: щелчок поворотника.
    pub fn step(
        &mut self,
        (car, signal): (&CarState, TurnSignal),
        (body, camera): (&Mat4, Vec3),
        weather: &CockpitWeather,
        cars: impl Iterator<Item = MirrorCar>,
        dt: f64,
    ) -> (CockpitPose, Option<bool>) {
        let mut parts = [Mat4::IDENTITY; 10];
        parts[0] = body.with_position(body.position() - camera);
        self.turn_wheel_and_needles(&mut parts, car, dt);
        self.move_gear_lever(&mut parts, car);
        let angle = self.wipers.step(weather, dt);
        for (wiper, pivot) in WIPERS.into_iter().enumerate() {
            parts[Part::LeftWiper as usize + wiper] = joint(&parts[0], pivot, WINDSHIELD_TILT, 0.02 + angle);
        }
        self.swing_freshener(&mut parts, car, dt);
        let (lights, clicked) = self.light_dashboard(car, signal, weather);
        self.find_cars_behind(car, cars, dt);
        self.time = (self.time + dt) % 600.0;
        let rain = self.wipers.wet_glass(dt);
        let pose = CockpitPose { parts, lights, mirror_cars: self.mirror_cars, time: self.time, speed: car.speed.abs(), rain };
        (pose, clicked)
    }
}
