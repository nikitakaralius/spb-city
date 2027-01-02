use shared::js::{cos, sin};
use std::f64::consts::PI;

use super::appearance::Appearance;
use super::person::Person;

/// Больше облачков не рисуем.
pub const BREATH_LIMIT: usize = 40;

/// Углы трёх квадратов одного облачка.
pub const BREATH_CORNERS: [[f32; 2]; 4] = [[-1.4, -1.4], [1.4, -1.4], [1.4, 1.4], [-1.4, 1.4]];
pub const BREATH_QUADS: usize = 3;

/// Облачко пара изо рта: `iA` и `iB`.
pub type Breath = [f32; 8];

pub fn breath_of(person: &Person, look: &Appearance, origin: [f64; 2]) -> Breath {
    let yaw = person.heading() - person.gaze.yaw;
    let mouth = if person.height_scale < 0.8 {
        ((1.12 * look.height_scale) / 0.6) * 0.66
    } else {
        look.height_scale * if person.is_sitting { 1.12 } else { 1.6 }
    };
    let x = person.x - origin[0] + sin(yaw) * 0.12;
    let z = -(person.y - origin[1]) - cos(yaw) * 0.12;
    [x, person.z + 0.17 + mouth, z, PI - yaw, (person.seed * 7.3) % 1.0, 0.0, 0.0, 0.0].map(|number| number as f32)
}
