use render::particles::Puff;
use shared::driving::drive::{Drive, DriveInput};
use shared::js::{cos, hypot, max, min, sin};
use shared::math::clamp;
use shared::random::Random;
use world::physics::driving::{CarState, Garage};

use super::camera::CarCamera;
use super::run_over::{Bumper, Moving, People, run_over};
use super::tire_traces::{Slips, TireTraces};
use crate::net::track::Push;

const BUMPER: Bumper = Bumper { edge: 0.7, slowest: 4.0, softest: 1.5 };
const FASTEST_SPIN: f64 = 5.0;

/// Меняет скорость машины игрока от удара и раскачивает её.
pub fn shove_car(car: &mut CarState, push: Push) {
    let (s, c) = (sin(car.heading), cos(car.heading));
    let right = push.x * c - push.y * s;
    car.speed += push.x * s + push.y * c;
    car.side_speed += right;
    car.yaw_rate = clamp(car.yaw_rate + push.spin, -FASTEST_SPIN, FASTEST_SPIN);
    car.roll_speed += clamp(right * 0.09, -0.6, 0.6);
}

/// Не даёт разогнаться сверх разрешённого, а сильно превысившему сам притормаживает.
fn limit_speed(car: &CarState, cap: f64, input: DriveInput) -> DriveInput {
    let room = cap - car.speed.abs();
    DriveInput { throttle: input.throttle * clamp(room, 0.0, 1.0), brake: max(input.brake, if room < -0.5 { 0.5 } else { 0.0 }), ..input }
}

/// Что вышло за шаг езды.
#[derive(Clone, Debug, Default)]
pub struct CarStep {
    /// На сколько повернулась машина: взгляд поворачивают вместе с ней.
    pub turned: f64,
    /// Сколько раз ударила прохожих. На каждый глухой звук: `Hit::Melon` громкостью 0.8.
    pub people_hit: usize,
    pub smoke: Vec<Puff>,
}

/// Машина игрока: расчёт езды, гараж, камера и следы.
#[derive(Default)]
pub struct Car {
    pub drive: Drive,
    pub garage: Garage,
    pub camera: CarCamera,
    pub traces: TireTraces,
    placement: Option<u32>,
}

impl Car {
    /// Сменили машину: прежний разгон и занос забыты, камера снаружи.
    pub fn change_vehicle(&mut self) {
        self.garage.reset();
        self.drive.reset();
        self.camera.chase();
    }

    fn hit_people(car: &mut CarState, people: &mut dyn People, dt: f64) -> usize {
        let (s, c) = (sin(car.heading), cos(car.heading));
        let moving = Moving {
            x: car.x,
            y: car.y,
            height: car.ground + 0.7,
            vx: s * car.speed + c * car.side_speed,
            vy: c * car.speed - s * car.side_speed,
            speed: hypot(&[car.speed, car.side_speed]),
        };
        let hits = run_over(people, moving, BUMPER, dt);
        for _ in 0..hits {
            car.speed *= 0.96;
        }
        hits
    }

    /// Шаг езды. `cap`: разрешённая скорость, `wet`: мокрая дорога от 0 до 1, `time`: секунды игры.
    /// Ручник для звука: `sound::car::CarVoice::hold_handbrake`.
    #[expect(clippy::too_many_arguments, reason = "соседи приходят аргументами шага")]
    pub fn step(
        &mut self,
        car: &mut CarState,
        mut input: DriveInput,
        cap: f64,
        people: Option<&mut dyn People>,
        wet: f64,
        time: f64,
        dt: f64,
        random: &mut dyn Random,
    ) -> CarStep {
        // короткое нажатие педали должно дойти, даже когда машина ещё не тронулась
        if self.placement != Some(car.placement) {
            self.drive.reset();
        }
        self.placement = Some(car.placement);
        let before = car.heading;
        let profile = self.garage.profile;
        car.vehicle = Some(profile);
        input.steering *= profile.steering_scale;
        input.throttle *= profile.power;
        let input = limit_speed(car, min(cap, profile.speed_limit.unwrap_or(cap)), input);
        self.drive.step(&mut car.drive, dt, &input);
        self.garage.step(&car.drive, self.drive.state.spin, dt);
        let people_hit = people.map_or(0, |people| Self::hit_people(car, people, dt));
        let smoke = self.traces.leave(car, Slips::from(&self.drive.state), wet, time, dt, random);
        CarStep { turned: car.heading - before, people_hit, smoke }
    }

    /// Куда повернуть взгляд в заносе.
    pub fn heading(&self, car: &CarState) -> f64 {
        self.camera.heading(car, self.drive.state.angle)
    }
}
