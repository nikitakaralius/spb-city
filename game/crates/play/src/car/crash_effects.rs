use render::particles::Puff;
use shared::js::{cos, min, round, sin};
use shared::math::Vec3;
use shared::random::Random;
use world::physics::standing::{StandingCar, StruckBody};

const SMOKING_DAMAGE: f64 = 9.0;

/// Осколки, искры и пыль в точке удара.
pub(super) fn wreckage([px, py]: [f64; 2], height: f64, [vx, vy]: [f64; 2], strength: f64) -> Vec<Puff> {
    if strength < 2.0 {
        return Vec::new();
    }
    let power = min(1.0, strength / 14.0);
    let (x, y, z) = (px, height + 0.55, -py);
    let shards = Puff {
        count: round(14.0 + 60.0 * power) as usize,
        place: Vec3::new(x, y, z),
        velocity: Vec3::new(vx * 0.35, 1.6 + 2.0 * power, -vy * 0.35),
        spread: 1.5 + 3.0 * power,
        size: 0.032,
        life: 1.1,
        gravity: 9.8,
        color: [0.72, 0.82, 0.88],
        alpha: 0.9,
    };
    let sparks = Puff {
        count: round(45.0 * power) as usize,
        place: Vec3::new(x, y - 0.1, z),
        velocity: Vec3::new(vx * 0.5, 1.2, -vy * 0.5),
        spread: 2.5 + 3.0 * power,
        size: 0.02,
        life: 0.45,
        gravity: 6.0,
        color: [4.0, 1.9, 0.5],
        alpha: 1.0,
    };
    let dust = Puff {
        count: round(3.0 + 6.0 * power) as usize,
        place: Vec3::new(x, y - 0.3, z),
        velocity: Vec3::new(vx * 0.15, 0.5, -vy * 0.15),
        spread: 0.7,
        size: 0.35,
        life: 0.9,
        gravity: -0.3,
        color: [0.42, 0.4, 0.38],
        alpha: 0.1,
    };
    if strength > 4.0 { vec![shards, sparks, dust] } else { vec![shards, dust] }
}

pub(super) fn smoke_from_hood(car: &StandingCar, body: &mut StruckBody, dt: f64, random: &mut dyn Random) -> Vec<Puff> {
    let mut puffs = Vec::new();
    if body.damage < SMOKING_DAMAGE {
        return puffs;
    }
    body.smoke += dt * 9.0;
    while body.smoke > 1.0 {
        puffs.push(Puff {
            count: 1,
            place: Vec3::new(car.x + sin(car.yaw) * 1.6, car.z + 1.05, -(car.y + cos(car.yaw) * 1.6)),
            velocity: Vec3::new(0.15, 0.9, 0.1),
            spread: 0.35,
            size: 0.3 + random.unit() * 0.3,
            life: 1.6,
            gravity: -0.5,
            color: [0.5; 3],
            alpha: 0.06,
        });
        body.smoke -= 1.0;
    }
    puffs
}

/// Аварийка: 760 миллисекунд на один миг.
pub(super) fn hazards(now: f64) -> f64 {
    1.0 + if now % 760.0 < 380.0 { 6.0 } else { 0.0 }
}
