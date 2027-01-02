use shared::js::{cos, or, sign, sin};
use shared::math::clamp;
use world::physics::standing::StandingCar;

const RESTITUTION: f64 = 0.3;
const SCRAPE: f64 = 0.35;
const SPIN_RESISTANCE: f64 = 1.3;
const HALF_LENGTH: f64 = 2.2;
const HALF_WIDTH: f64 = 0.95;
const MARGIN: f64 = 0.3;

/// Для столкновений кузов: четыре круга по длине.
pub const CIRCLES: [f64; 4] = [1.38, 0.46, -0.46, -1.38];
pub const CIRCLE_RADIUS: f64 = 0.84;

/// Тело при ударе: место, скорость, вращение и масса.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub spin: f64,
    pub mass: f64,
}

impl Solid {
    /// Стена: её не сдвинуть.
    pub const WALL: Self = Self { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, spin: 0.0, mass: f64::INFINITY };

    pub fn of(car: &StandingCar) -> Self {
        Self { x: car.x, y: car.y, vx: car.vx, vy: car.vy, spin: car.spin, mass: car.mass }
    }

    /// Возвращает машине скорость после удара.
    pub fn apply(&self, car: &mut StandingCar) {
        (car.vx, car.vy, car.spin) = (self.vx, self.vy, self.spin);
    }

    fn turning_arm(&self, [px, py]: [f64; 2], nx: f64, ny: f64) -> f64 {
        if self.mass == f64::INFINITY { 0.0 } else { (py - self.y) * nx - (px - self.x) * ny }
    }

    fn velocity_at(&self, [px, py]: [f64; 2]) -> [f64; 2] {
        [self.vx + self.spin * (py - self.y), self.vy - self.spin * (px - self.x)]
    }

    fn response(&self, arm: f64) -> f64 {
        (1.0 + (arm * arm) / SPIN_RESISTANCE) / self.mass
    }

    fn push(&mut self, jx: f64, jy: f64, at: [f64; 2]) {
        if self.mass == f64::INFINITY {
            return;
        }
        self.vx += jx / self.mass;
        self.vy += jy / self.mass;
        self.spin += self.turning_arm(at, jx, jy) / (self.mass * SPIN_RESISTANCE);
    }
}

/// Удар двух тел в точке `at`, нормаль смотрит от второго к первому. Ответ: скорость сближения, 0, если они расходятся.
pub fn collide(first: &mut Solid, second: &mut Solid, [nx, ny]: [f64; 2], at: [f64; 2]) -> f64 {
    let (a, b) = (first.velocity_at(at), second.velocity_at(at));
    let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
    let closing = -(dx * nx + dy * ny);
    if closing <= 0.0 {
        return 0.0;
    }
    let along = |x: f64, y: f64| first.response(first.turning_arm(at, x, y)) + second.response(second.turning_arm(at, x, y));
    let (tx, ty) = (-ny, nx);
    let impulse = ((1.0 + if closing > 1.0 { RESTITUTION } else { 0.0 }) * closing) / along(nx, ny);
    let drag = clamp(-(dx * tx + dy * ty) / along(tx, ty), -SCRAPE * impulse, SCRAPE * impulse);
    let (jx, jy) = (nx * impulse + tx * drag, ny * impulse + ty * drag);
    first.push(jx, jy, at);
    second.push(-jx, -jy, at);
    closing
}

/// Ближайшая точка снаружи машины для пешехода. Пусто, если он и так не внутри.
pub fn step_outside(car: &StandingCar, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let (dx, dy) = (x - car.x, y - car.y);
    if dx * dx + dy * dy > 9.0 {
        return None;
    }
    let (s, c) = (sin(car.yaw), cos(car.yaw));
    let (forward, right) = (dx * s + dy * c, dx * c - dy * s);
    let (length, width) = (HALF_LENGTH + MARGIN - forward.abs(), HALF_WIDTH + MARGIN - right.abs());
    if length <= 0.0 || width <= 0.0 {
        return None;
    }
    let (f, r) =
        if length < width { (forward + sign(or(forward, 1.0)) * length, right) } else { (forward, right + sign(or(right, 1.0)) * width) };
    Some([car.x + s * f + c * r, car.y + c * f - s * r])
}
