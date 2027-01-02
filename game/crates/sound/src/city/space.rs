//! На что похоже место вокруг: двор, улица, простор или зал метро.

use std::f64::consts::PI;

use shared::js;

/// Дальше стены почти не слышно, метры.
pub const HEARING: f64 = 60.0;
const CLOSE: f64 = 15.0;
const HIGH_UP: f64 = 18.0;

/// Доли двора, улицы, простора и зала, вместе единица.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub yard: f64,
    pub street: f64,
    pub open: f64,
    pub hall: f64,
}

/// Чистое поле или небо.
pub const OPEN: Space = Space { yard: 0.0, street: 0.0, open: 1.0, hall: 0.0 };

/// Станция метро.
pub const HALL: Space = Space { yard: 0.0, street: 0.0, open: 0.0, hall: 1.0 };

fn between(value: f64, from: f64, to: f64) -> f64 {
    let share = js::clamp((value - from) / (to - from), 0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

impl Space {
    /// По расстояниям до стен вокруг. Высоко над крышами стен уже нет.
    pub fn describe(distances: &[f64], height: f64) -> Self {
        let walls = distances.iter().fold(0.0, |sum, distance| sum + js::clamp((HEARING - distance) / (HEARING - CLOSE), 0.0, 1.0))
            / distances.len() as f64;
        let enclosed = walls * (1.0 - between(height, HIGH_UP, HIGH_UP * 2.0));
        let yard = between(enclosed, 0.66, 0.92);
        let street = between(enclosed, 0.04, 0.3) * (1.0 - yard);
        Self { yard, street, open: 1.0 - yard - street, hall: 0.0 }
    }
}

pub const RAYS: usize = 16;
const STEP: f64 = 2.5;
const PER_CALL: usize = 4;

/// Меряет расстояния до стен вокруг, по нескольку лучей за раз.
pub struct SpaceProbe {
    distances: [f64; RAYS],
    next: usize,
}

impl Default for SpaceProbe {
    fn default() -> Self {
        Self { distances: [HEARING; RAYS], next: 0 }
    }
}

impl SpaceProbe {
    /// `is_wall` отвечает, внутри ли здания точка.
    pub fn look(&mut self, x: f64, y: f64, mut is_wall: impl FnMut(f64, f64) -> bool) -> &[f64; RAYS] {
        for _ in 0..PER_CALL {
            self.distances[self.next] = measure(x, y, self.next, &mut is_wall);
            self.next = (self.next + 7) % RAYS;
        }
        &self.distances
    }
}

fn measure(x: f64, y: f64, ray: usize, is_wall: &mut impl FnMut(f64, f64) -> bool) -> f64 {
    let angle = (ray as f64 / RAYS as f64) * PI * 2.0;
    let (step_x, step_y) = (js::sin(angle) * STEP, js::cos(angle) * STEP);
    (1..).map(f64::from).take_while(|i| i * STEP < HEARING).find(|i| is_wall(x + step_x * i, y + step_y * i)).map_or(HEARING, |i| i * STEP)
}
