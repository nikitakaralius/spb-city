use shared::driving::vehicles::HullCircle;
use shared::js::{cos, max, min, or, sign, sin};
use shared::math::clamp;
use world::physics::contacts::{CarOwner, Hit};
use world::physics::driving::CarState;

use super::{DriveEvent, PlayerCar};
use crate::car::crash::Crash;
use crate::car::obstacles::CarStreet;

/// Дальше этого за один толчок кузов не сдвинуть.
const LONGEST_PUSH: f64 = 0.45;
const SUBSTEP: f64 = 0.35;
const MOST_SUBSTEPS: f64 = 8.0;
/// Слабее этого удар не замечают.
const SOFT_IMPACT: f64 = 1.2;

/// Движение кузова за кадр.
#[derive(Clone, Copy, Debug)]
pub(super) struct Motion {
    pub sin: f64,
    pub cos: f64,
    pub velocity: [f64; 2],
    /// Последнее, чего коснулись.
    pub hit: Hit,
    pub impact: f64,
    pub start: [f64; 2],
}

impl Motion {
    pub fn new(car: &CarState) -> Self {
        let (sin, cos) = (sin(car.heading), cos(car.heading));
        Self { sin, cos, velocity: [0.0; 2], hit: Hit::Nothing, impact: 0.0, start: [car.x, car.y] }
    }

    /// Раскладывает скорость машины по осям города.
    pub fn read_speed(&mut self, car: &CarState) {
        self.velocity =
            [self.sin * car.speed + self.cos * car.side_speed, self.cos * car.speed - self.sin * car.side_speed];
    }

    fn circle_at(&self, car: &CarState, circle: &HullCircle) -> [f64; 2] {
        [car.x + self.sin * circle.along + self.cos * circle.side, car.y + self.cos * circle.along - self.sin * circle.side]
    }

    /// Гасит скорость навстречу препятствию. `bounce`: сколько её вернуть.
    pub fn lose_normal_speed(&mut self, normal: [f64; 2], normal_speed: f64, bounce: f64) {
        self.impact = max(self.impact, -normal_speed);
        self.velocity[0] -= normal[0] * normal_speed * bounce;
        self.velocity[1] -= normal[1] * normal_speed * bounce;
    }
}

impl PlayerCar {
    fn press_circle(&mut self, street: &mut CarStreet<'_>, crash: &mut Crash, motion: &mut Motion, circle: &HullCircle) {
        let car = &mut self.state;
        let [x, y] = motion.circle_at(car, circle);
        let pressed = street.obstacles.contacts.press(x, y, circle.radius);
        if pressed.hit == Hit::Nothing {
            return;
        }
        motion.hit = pressed.hit;
        let [push_x, push_y] = pressed.push;
        let depth = (push_x * push_x + push_y * push_y).sqrt();
        if depth < 0.00001 {
            return;
        }
        let normal = [push_x / depth, push_y / depth];
        let depth = min(depth, LONGEST_PUSH);
        car.x += normal[0] * depth;
        car.y += normal[1] * depth;
        let side = normal[0] * motion.cos - normal[1] * motion.sin;
        car.heading += clamp(side * depth * circle.along * 0.32, -0.06, 0.06);
        let normal_speed = motion.velocity[0] * normal[0] + motion.velocity[1] * normal[1];
        let strike = if let Hit::Car(Some(owner)) = pressed.hit {
            let [x, y] = motion.circle_at(car, circle);
            let at = [x - normal[0] * circle.radius, y - normal[1] * circle.radius];
            crash.strike(street, car, owner, motion.velocity, normal, at)
        } else {
            None
        };
        if let Some((velocity, impact)) = strike {
            motion.velocity = velocity;
            motion.impact = max(motion.impact, impact);
        } else if normal_speed < 0.0 {
            motion.lose_normal_speed(normal, normal_speed, 1.12);
            let damping = 1.0 - min(0.5, -normal_speed * 0.03);
            motion.velocity = motion.velocity.map(|speed| speed * damping);
        }
        (motion.sin, motion.cos) = (sin(car.heading), cos(car.heading));
        car.speed = motion.velocity[0] * motion.sin + motion.velocity[1] * motion.cos;
        car.side_speed = motion.velocity[0] * motion.cos - motion.velocity[1] * motion.sin;
    }

    /// Скорость у стены падает до той, с которой машина правда едет.
    fn lose_speed_at_wall(&mut self, motion: &Motion, dt: f64) {
        if motion.hit != Hit::Solid || dt <= 0.0 {
            return;
        }
        let car = &mut self.state;
        let actual = ((car.x - motion.start[0]) * motion.sin + (car.y - motion.start[1]) * motion.cos) / dt;
        if car.speed.abs() > actual.abs() + 0.3 {
            car.speed += (actual - car.speed) * min(1.0, dt * 8.0);
        }
    }

    pub(super) fn move_through_obstacles(&mut self, street: &mut CarStreet<'_>, crash: &mut Crash, motion: &mut Motion, dt: f64) {
        let travel = self.state.speed.abs() * dt + self.state.side_speed.abs() * dt;
        let substeps = min(MOST_SUBSTEPS, or((travel / SUBSTEP).ceil(), 1.0));
        street.collect([self.state.x, self.state.y], self.state.ground, 4.5 + travel, None);
        let hull = self.car.garage.profile.hull();
        for _ in 0..substeps as usize {
            motion.read_speed(&self.state);
            self.state.x += (motion.velocity[0] * dt) / substeps;
            self.state.y += (motion.velocity[1] * dt) / substeps;
            for circle in &hull {
                self.press_circle(street, crash, motion, circle);
            }
        }
        self.lose_speed_at_wall(motion, dt);
    }

    pub(super) fn feel_impact(
        &mut self,
        street: &CarStreet<'_>,
        crash: &mut Crash,
        motion: &Motion,
        speed_before: f64,
        events: &mut Vec<DriveEvent>,
    ) {
        if motion.impact <= SOFT_IMPACT {
            return;
        }
        self.hits += 1;
        events.push(DriveEvent::Bump { volume: min(1.0, motion.impact / 13.0), impact: motion.impact });
        crash.crunch([self.state.x, self.state.y], motion.impact);
        self.state.pitch_speed += motion.impact * 0.05 * sign(speed_before);
        self.state.heave_speed -= motion.impact * 0.03;
        let has_driver = match motion.hit {
            Hit::Car(Some(CarOwner::Traffic(_))) => true,
            Hit::Car(Some(CarOwner::Standing(id))) => street.standing.get(id).is_some_and(|car| car.body.is_none()),
            _ => false,
        };
        if has_driver {
            events.push(DriveEvent::Honk);
        }
    }
}
