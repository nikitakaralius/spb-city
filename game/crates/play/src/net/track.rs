use shared::js::{cos, hypot, sin};
use shared::math::{clamp, lerp, wrap_angle};
use shared::motion::approach;

use super::Movement;
use super::protocol::Mode;

/// На сколько удар меняет скорость и вращение машины.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Push {
    pub x: f64,
    pub y: f64,
    pub spin: f64,
}

/// Какую часть скорости сближения при ударе получает вторая машина.
const SHARE: f64 = 0.65;

impl Push {
    /// Скорость сближения, от которой машину толкнуло с такой силой.
    pub fn strength(&self) -> f64 {
        hypot(&[self.x, self.y]) / SHARE
    }
}

impl std::ops::Add for Push {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y, spin: self.spin + other.spin }
    }
}

/// Толчок, на который хозяин ещё не ответил.
#[derive(Clone, Copy, Debug)]
struct Shove {
    push: Push,
    left: f64,
    /// Что хозяин рассказал до толчка.
    before: Movement,
}

const BEHIND: f64 = 120.0;
const LONGEST_GUESS: f64 = 400.0;
const MEMORY: f64 = 1000.0;
const STEP: f64 = 50.0;
const JUMP: f64 = 25.0;
/// Истребитель пролетает столько между двумя соседними рассказами о себе, даже если один потерялся.
const JET_JUMP: f64 = 100.0;
const CORRECTION: f64 = 9.0;
/// Толчок виден здесь раньше, чем хозяин машины расскажет о новом движении. Дольше стольких секунд ответа не ждём.
const AHEAD: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default)]
struct Offset {
    x: f64,
    y: f64,
    height: f64,
    yaw: f64,
}

/// Где окажется игрок через столько миллисекунд, если не сменит скорость и поворот.
pub fn predict(motion: &Movement, later: f64) -> Movement {
    let time = clamp(later, 0.0, LONGEST_GUESS) / 1000.0;
    let half = (motion.spin * time) / 2.0;
    let (s, c) = (sin(half), cos(half));
    Movement {
        x: motion.x + (motion.vx * c + motion.vy * s) * time,
        y: motion.y + (motion.vy * c - motion.vx * s) * time,
        yaw: motion.yaw + motion.spin * time,
        ..*motion
    }
}

fn between(from: &Movement, to: &Movement, time: f64) -> Movement {
    let start = from.at.max(to.at - 3.0 * STEP);
    let part = clamp((time - start) / shared::js::or(to.at - start, 1.0), 0.0, 1.0);
    let turn = |a: f64, b: f64| a + wrap_angle(b - a) * part;
    Movement {
        x: lerp(from.x, to.x, part),
        y: lerp(from.y, to.y, part),
        height: lerp(from.height, to.height, part),
        yaw: turn(from.yaw, to.yaw),
        pitch: turn(from.pitch, to.pitch),
        ..*to
    }
}

/// Дальше стольких метров за один шаг не едут и не летят: игрока перенесло.
pub fn jump_of(mode: Mode) -> f64 {
    if mode == Mode::Jet { JET_JUMP } else { JUMP }
}

/// Тем же способом движется: с куполом и без него это один полёт.
pub fn is_same_way(from: Mode, to: Mode) -> bool {
    from == to || (from.is_in_air() && to.is_in_air())
}

fn is_jump(from: &Movement, to: &Movement) -> bool {
    !is_same_way(from.mode, to.mode) || hypot(&[to.x - from.x, to.y - from.y]) > jump_of(to.mode)
}

/// Хозяин уже рассказал о движении после толчка.
fn has_felt(motion: &Movement, Shove { push: Push { x, y, .. }, before, .. }: &Shove) -> bool {
    (motion.vx - before.vx) * x + (motion.vy - before.vy) * y > (x * x + y * y) / 2.0
}

/// Движение другого игрока. Пеший виден чуть в прошлом, зато точно, машина там, где она сейчас по прогнозу.
#[derive(Clone, Debug)]
pub struct Track {
    behind: f64,
    /// Всегда есть хотя бы одно место.
    samples: Vec<Movement>,
    offset: Offset,
    outdated: Option<Movement>,
    shove: Option<Shove>,
    shoved: f64,
}

impl Track {
    pub fn new(first: Movement) -> Self {
        Self::behind(first, BEHIND)
    }

    /// Пеший отстаёт от настоящего на столько миллисекунд.
    pub fn behind(first: Movement, behind: f64) -> Self {
        Self { behind, samples: vec![first], offset: Offset::default(), outdated: None, shove: None, shoved: f64::NEG_INFINITY }
    }

    fn newest(&self) -> &Movement {
        &self.samples[self.samples.len() - 1]
    }

    pub fn push(&mut self, motion: Movement) {
        let last = *self.newest();
        if motion.at <= last.at {
            return;
        }
        if is_jump(&last, &motion) {
            self.samples = vec![motion];
            self.offset = Offset::default();
            self.outdated = None;
            self.shove = None;
            return;
        }
        self.shove = self.shove.filter(|shove| !has_felt(&motion, shove));
        self.outdated = self.outdated.or(Some(last));
        self.samples.retain(|sample| sample.at > motion.at - MEMORY);
        self.samples.push(motion);
    }

    /// Машину толкнули в этой игре: она отлетает сразу, не дожидаясь ответа хозяина.
    pub fn nudge(&mut self, push: Push) {
        let earlier = self.shove.map_or(Push::default(), |shove| shove.push);
        let before = self.shove.map_or(*self.newest(), |shove| shove.before);
        self.shove = Some(Shove { push: push + earlier, left: AHEAD, before });
    }

    fn past(&self, time: f64) -> Movement {
        match self.samples.iter().position(|sample| sample.at > time) {
            None => predict(self.newest(), time - self.newest().at),
            Some(0) => self.samples[0],
            Some(after) => between(&self.samples[after - 1], &self.samples[after], time),
        }
    }

    fn corrected(&self, place: Movement) -> Movement {
        let Offset { x, y, height, yaw } = self.offset;
        Movement { x: place.x + x, y: place.y + y, height: place.height + height, yaw: place.yaw + yaw, ..place }
    }

    fn present(motion: &Movement, now: f64) -> Movement {
        predict(motion, now - motion.at)
    }

    /// Новое положение не двигает машину рывком: разница с тем, что уже показано, гаснет постепенно.
    fn keep_smooth(&mut self, outdated: Movement, now: f64) {
        let (before, after) = (self.corrected(Self::present(&outdated, now)), Self::present(self.newest(), now));
        let is_forgotten = now - outdated.at > LONGEST_GUESS && now - self.shoved > LONGEST_GUESS;
        self.offset = if is_forgotten {
            Offset::default()
        } else {
            Offset {
                x: before.x - after.x,
                y: before.y - after.y,
                height: before.height - after.height,
                yaw: wrap_angle(before.yaw - after.yaw),
            }
        };
    }

    pub fn show(&mut self, now: f64, dt: f64) -> Movement {
        if self.newest().mode != Mode::Car {
            return self.past(now - self.behind);
        }
        if let Some(outdated) = self.outdated.take() {
            self.keep_smooth(outdated, now);
        }
        let Some(Shove { push: Push { x, y, spin }, left, before }) = self.shove else {
            let fade = 1.0 - approach(dt, CORRECTION);
            let Offset { x, y, height, yaw } = &mut self.offset;
            for part in [x, y, height, yaw] {
                *part *= fade;
            }
            return self.corrected(Self::present(self.newest(), now));
        };
        self.shoved = now;
        self.offset.x += x * dt;
        self.offset.y += y * dt;
        self.offset.yaw += spin * dt;
        self.shove = (left > dt).then_some(Shove { push: Push { x, y, spin }, left: left - dt, before });
        let place = self.corrected(Self::present(self.newest(), now));
        Movement { vx: place.vx + x, vy: place.vy + y, spin: place.spin + spin, ..place }
    }
}
