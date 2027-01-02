use render::particles::Puff;
use shared::driving::drive::DriveState;
use shared::js::{cos, hypot, sin};
use shared::math::{Vec3, clamp};
use shared::random::Random;
use world::physics::driving::CarState;

use super::skid_marks::SkidMarks;

const WHEELS: [[f64; 2]; 4] = [[0.66, 1.21], [-0.66, 1.21], [0.66, -1.21], [-0.66, -1.21]];

/// Как скользят оси и буксуют колёса.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slips {
    pub rear: f64,
    pub front: f64,
    pub spin: f64,
}

impl From<&DriveState> for Slips {
    fn from(state: &DriveState) -> Self {
        Self { rear: state.slip_rear, front: state.slip_front, spin: state.spin }
    }
}

/// Следы шин и дым из-под задних колёс.
#[derive(Clone, Debug, Default)]
pub struct TireTraces {
    pub marks: SkidMarks,
    smoke: f64,
}

fn wheel_points(car: &CarState) -> [Vec3; 4] {
    let (s, c) = (sin(car.heading), cos(car.heading));
    let wheels = car.vehicle.map_or(WHEELS, |vehicle| vehicle.wheels());
    wheels.map(|[x, f]| Vec3::new(car.x + s * f + c * x, car.ground + 0.015, -(car.y + c * f - s * x)))
}

fn puff(car: &CarState, points: &[Vec3; 4], burn: f64, random: &mut dyn Random) -> Puff {
    let point = points[if random.unit() < 0.5 { 2 } else { 3 }];
    let shade = 0.42 + random.unit() * 0.16;
    Puff {
        count: 1,
        place: Vec3::new(point.x, point.y + 0.12, point.z),
        velocity: Vec3::new(sin(car.heading) * car.speed * 0.12, 0.7, -cos(car.heading) * car.speed * 0.12),
        spread: 0.7,
        size: 0.35 + random.unit() * 0.5,
        life: 0.7 + random.unit() * 0.9,
        gravity: -0.7,
        color: [shade; 3],
        alpha: 0.018 + burn * 0.026,
    }
}

impl TireTraces {
    /// `wet`: мокрая дорога от 0 до 1, `time`: секунды игры. Ответ: клубы дыма.
    pub fn leave(&mut self, car: &CarState, slips: Slips, wet: f64, time: f64, dt: f64, random: &mut dyn Random) -> Vec<Puff> {
        let speed = hypot(&[car.speed, car.side_speed]);
        let points = wheel_points(car);
        let side = Vec3::new(cos(car.heading), 0.0, sin(car.heading));
        for (i, point) in points.into_iter().enumerate() {
            let slip = if i < 2 { slips.front * 0.7 } else { slips.rear };
            let is_rubbing = speed > 1.5 || slips.spin > 0.5;
            let strength = if is_rubbing { clamp((slip - 0.24) * 2.0, 0.0, 0.72) * (1.0 - wet * 0.7) } else { 0.0 };
            self.marks.skid(i, point, side, strength, time);
        }
        let burn = clamp((slips.rear - 0.3) * 2.2, 0.0, 1.0) * clamp((speed + slips.spin * 5.0) / 6.0, 0.0, 1.0) * (1.0 - wet * 0.6);
        self.smoke += burn * dt * 170.0;
        let mut puffs = Vec::new();
        while self.smoke > 1.0 {
            puffs.push(puff(car, &points, burn, random));
            self.smoke -= 1.0;
        }
        puffs
    }
}
