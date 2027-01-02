use shared::js::{cos, hypot, max, min, sign, sin};
use shared::math::clamp;
use world::physics::standing::{StandingCar, StruckBody};

const GRAVITY: f64 = 9.81;
const SWAY_LIMIT: f64 = 0.11;
/// Место в качке, жёсткость и затухание: клевок, крен, прыжок.
const SPRINGS: [(usize, f64, f64); 3] = [(0, 85.0, 5.0), (2, 85.0, 5.0), (4, 150.0, 8.0)];

/// Мокрая дорога и зима, от 0 до 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoadGrip {
    pub wet: f64,
    pub winter: f64,
}

fn toward(value: f64, amount: f64) -> f64 {
    value - sign(value) * min(value.abs(), amount)
}

/// Раскачивает кузов с курсом `yaw` от изменения скорости.
pub fn rock(sway: &mut [f64; 6], yaw: f64, [jx, jy]: [f64; 2]) {
    let (s, c) = (sin(yaw), cos(yaw));
    let (forward, right) = (jx * s + jy * c, jx * c - jy * s);
    sway[1] = clamp(sway[1] - forward * 0.09, -0.7, 0.7);
    sway[3] = clamp(sway[3] + right * 0.13, -0.9, 0.9);
    sway[5] += min(0.5, hypot(&[forward, right]) * 0.05);
}

pub fn sway(sway: &mut [f64; 6], dt: f64) {
    let steps = (dt / 0.02).ceil();
    for _ in 0..steps as usize {
        for (at, stiffness, damping) in SPRINGS {
            sway[at + 1] -= (sway[at] * stiffness + sway[at + 1] * damping) * (dt / steps);
            sway[at] = clamp(sway[at] + sway[at + 1] * (dt / steps), -SWAY_LIMIT, SWAY_LIMIT);
        }
    }
}

/// Трение о дорогу: вдоль машина катится, поперёк скребёт резиной. `brakes`: насколько держат тормоза.
pub fn slide_on_road(car: &mut StandingCar, brakes: f64, dt: f64, road: RoadGrip) {
    let (s, c) = (sin(car.yaw), cos(car.yaw));
    let grip = 1.0 - 0.25 * road.wet - 0.55 * road.winter;
    let spin = car.spin.abs() * 1.2;
    let total = hypot(&[car.vx, car.vy]) + spin + 0.001;
    let across = car.vx * c - car.vy * s;
    let forward = toward(car.vx * s + car.vy * c, brakes * 0.36 * GRAVITY * grip * dt);
    let right = toward(across, (0.5 * GRAVITY * grip * dt * max(0.35, across.abs())) / max(0.35, total));
    car.vx = s * forward + c * right;
    car.vy = c * forward - s * right;
    car.spin = toward(car.spin, ((2.4 * grip * spin) / total + 0.35) * dt);
}

pub(super) fn fall_asleep(car: &mut StandingCar, body: &mut StruckBody, is_touched: bool) {
    body.is_awake = is_touched || hypot(&[car.vx, car.vy]) > 0.04 || car.spin.abs() > 0.02;
    if !body.is_awake {
        (car.vx, car.vy, car.spin) = (0.0, 0.0, 0.0);
    }
}
