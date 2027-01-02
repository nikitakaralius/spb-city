use shared::js;
use shared::motion::FixedStep;

use crate::weapon::catalog::v;
use crate::weapon::projection::Placing;

/// Оружие вполоборота перед глазами: видно левый бок и верх, приклад остаётся у плеча.
const LOOK: Placing = Placing::new(v(0.02, 0.0, -0.53), v(0.16, 0.7, 0.24));
/// Осматривают одной рукой: левая отпускает рукоять и уходит вниз из кадра.
pub const HAND: Placing = Placing::new(v(-0.12, -0.5, 0.12), v(0.0, -0.5, 0.0));

/// Частота и затухание места, наклона, поворота и крена.
type Pace = [[f64; 2]; 4];
/// Сначала перекатывается кисть, потом поворачивается ствол, последним доезжает само оружие.
const RAISE: Pace = [[11.0, 0.78], [13.0, 0.62], [12.0, 0.74], [15.0, 0.58]];
const LOWER: Pace = [[17.0, 0.95], [18.0, 0.9], [19.0, 0.95], [16.0, 0.85]];
/// Ниже по пути: оружие проходит дугой, а не по прямой.
const DIP: f64 = 0.05;
/// Насколько оружие поворачивается вслед за курсором: наклон, поворот, крен, быстрота.
const FOLLOW_PITCH: f64 = 0.05;
const FOLLOW_YAW: f64 = -0.09;
const FOLLOW_ROLL: f64 = -0.05;
const FOLLOW_RATE: f64 = 7.0;
const BREATH_LIFT: f64 = 0.0022;
const BREATH_ROLL: f64 = 0.008;
const BREATH_PITCH: f64 = 0.005;
const STILL: f64 = 0.001;

#[derive(Clone, Copy, Debug, Default)]
struct Pull {
    value: f64,
    speed: f64,
}

impl Pull {
    fn step(&mut self, goal: f64, [frequency, damping]: [f64; 2], dt: f64) {
        self.speed += (frequency * frequency * (goal - self.value) - 2.0 * damping * frequency * self.speed) * dt;
        self.value += self.speed * dt;
    }

    fn is_still(&self) -> bool {
        self.value.abs() < STILL && self.speed.abs() < STILL * 10.0
    }
}

/// Движение оружия при осмотре: с весом, с перелётом и с лёгким дыханием.
#[derive(Clone, Debug)]
pub struct BenchMotion {
    parts: [Pull; 4],
    clock: FixedStep,
    lean: [f64; 2],
    time: f64,
    is_active: bool,
}

impl Default for BenchMotion {
    fn default() -> Self {
        Self { parts: Default::default(), clock: FixedStep::new(1.0 / 240.0), lean: [0.0; 2], time: 0.0, is_active: false }
    }
}

impl BenchMotion {
    /// `cursor`: курсор от середины экрана, от -1 до 1.
    pub fn step(&mut self, dt: f64, is_open: bool, cursor: [f64; 2]) {
        self.is_active |= is_open;
        if !self.is_active {
            return;
        }
        self.time += dt;
        let (goal, pace) = if is_open { (1.0, RAISE) } else { (0.0, LOWER) };
        let Self { parts, clock, lean, .. } = self;
        clock.advance(dt, |tick| {
            for (part, pace) in parts.iter_mut().zip(pace) {
                part.step(goal, pace, tick);
            }
            for (lean, cursor) in lean.iter_mut().zip(cursor) {
                *lean += ((if is_open { cursor } else { 0.0 }) - *lean) * FOLLOW_RATE * tick;
            }
        });
        if !is_open && self.parts.iter().all(Pull::is_still) {
            self.parts = Default::default();
            self.is_active = false;
            self.time = 0.0;
        }
    }

    /// Место оружия: `carried`, пока его не осматривают, `away`: насколько дальше от глаз его держать.
    pub fn place(&self, carried: Placing, away: f64) -> Placing {
        if !self.is_active {
            return carried;
        }
        let [at, pitch, yaw, roll] = self.parts.map(|part| part.value);
        let [across, up] = self.lean;
        let breath = js::sin(self.time * 1.7);
        let between = |from: f64, to: f64, share: f64| from + (to - from) * share;
        let (shift, turn) = (carried.shift, carried.turn);
        Placing {
            shift: v(
                between(shift.x, LOOK.shift.x, at),
                between(shift.y, LOOK.shift.y, at) - DIP * 4.0 * at * (1.0 - at) + BREATH_LIFT * breath * at,
                between(shift.z, LOOK.shift.z - away, at),
            ),
            turn: v(
                between(turn.x, LOOK.turn.x + FOLLOW_PITCH * up + BREATH_PITCH * js::sin(self.time * 1.1), pitch),
                between(turn.y, LOOK.turn.y + FOLLOW_YAW * across, yaw),
                between(turn.z, LOOK.turn.z + FOLLOW_ROLL * across + BREATH_ROLL * breath, roll),
            ),
        }
    }
}
