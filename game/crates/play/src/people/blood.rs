use render::particles::Puff;
use shared::js::{or, pow, sin};
use shared::math::{Vec3, length2};
use world::people::crowd::person::People;

use super::Street;
use super::bodies::{FALL_TIME, Fallen};
use super::hits::Cylinder;
use crate::shots::Spill;

const SPURT_TIME: f64 = 1.3;

/// Брызги от попадания.
pub fn splatter(street: &mut Street<'_>, Cylinder { x, z, bottom, height, .. }: Cylinder, dir: [f64; 3], count: u32) {
    let length = or(length2(dir[0], dir[2]), 1.0);
    let (along_x, along_z) = (dir[0] / length, dir[2] / length);
    for i in 0..count {
        let random = &mut *street.random;
        let far = if f64::from(i) < f64::from(count) * 0.75 { 0.5 + pow(random.unit(), 1.5) * 3.2 } else { -0.3 - random.unit() * 1.2 };
        let side = (random.unit() - 0.5) * (0.5 + far.abs() * 0.7);
        let roll = random.unit();
        let spill = Spill {
            x: x + along_x * far - along_z * side,
            y: bottom,
            z: z + along_z * far + along_x * side,
            size: (0.07 + roll * roll * 0.28) * height * 0.6,
            grow: 0.12,
            normal: None,
            delay: 0.15 + far.abs() * 0.12,
        };
        street.world.spill(spill, random);
    }
}

/// Струя из раны упавшего.
pub fn spurt(state: &Fallen, people: &People, age: f64) -> Option<Puff> {
    if age > SPURT_TIME {
        return None;
    }
    let Cylinder { bottom, height, .. } = state.body;
    let [x, z] = state.point_along(people, 0.6 * height * state.amount);
    let power = 1.0 - age / SPURT_TIME;
    Some(Puff {
        count: 3,
        place: Vec3::new(x, bottom + height * 0.7 * (1.0 - state.amount) + 0.2, z),
        velocity: Vec3::new(0.0, 1.0 + 2.6 * power * (0.6 + 0.4 * sin(age * 22.0)), 0.0),
        spread: 1.1,
        size: 0.03,
        life: 0.6,
        gravity: 9.8,
        color: [0.28, 0.006, 0.006],
        alpha: 1.0,
    })
}

/// Лужа под лежащим, одна на человека. `roll`: её размер, от 0 до 1.
pub fn puddle(state: &Fallen, people: &People, roll: f64) -> Spill {
    let [x, z] = state.point_along(people, 0.62 * state.body.height);
    Spill { x, y: state.body.bottom, z, size: 0.95 + roll * 0.35, grow: 5.0, normal: None, delay: 0.0 }
}

pub fn is_puddle_due(state: &Fallen, age: f64) -> bool {
    !state.has_bled && age > FALL_TIME
}
