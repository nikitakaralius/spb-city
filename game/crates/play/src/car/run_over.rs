use shared::js::{max, min};
use shared::math::Vec3;

const REACH: f64 = 2.1;

/// Кого нашёл луч.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ahead {
    /// Номер человека, его же получит `hit`.
    pub person: u64,
    /// Уже лежит.
    pub is_lying: bool,
}

/// Прохожие под огнём и под колёсами.
pub trait People {
    fn trace(&self, from: Vec3, direction: Vec3, reach: f64) -> Option<Ahead>;

    fn hit(&mut self, person: u64, direction: Vec3, force: f64);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moving {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub vx: f64,
    pub vy: f64,
    pub speed: f64,
}

/// Бампер: полуширина, скорость, с которой он сбивает, и самый слабый удар.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bumper {
    pub edge: f64,
    pub slowest: f64,
    pub softest: f64,
}

/// Ищет прохожих перед бампером тремя лучами и бросает найденных вперёд и вверх. Ответ: сколько раз попал.
pub fn run_over(people: &mut dyn People, car: Moving, bumper: Bumper, dt: f64) -> usize {
    let Moving { x, y, height, vx, vy, speed } = car;
    if speed < bumper.slowest {
        return 0;
    }
    let heading = Vec3::new(vx / speed, 0.0, -vy / speed);
    let mut hits = 0;
    for offset in [-bumper.edge, 0.0, bumper.edge] {
        let from = Vec3::new(x - heading.z * offset, height, -y + heading.x * offset);
        let Some(found) = people.trace(from, heading, REACH + speed * dt).filter(|found| !found.is_lying) else { continue };
        people.hit(found.person, Vec3::new(heading.x, 0.25, heading.z), min(4.0, max(bumper.softest, speed / 5.0)));
        hits += 1;
    }
    hits
}
