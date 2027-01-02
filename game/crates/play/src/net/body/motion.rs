use std::f64::consts::PI;

use shared::js::{atan2, cos, exp, hypot, max, min, sign, sin};
use shared::math::{clamp, lerp, wrap_angle};
use shared::motion::{approach, smooth};

use crate::net::protocol::{Mode, Stance};

/// Как тело движется сейчас. Скорости в м/с, углы в радианах, доли от 0 до 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub vx: f64,
    pub vy: f64,
    pub pace: f64,
    /// Доля круга шага: в начале круга левая ступня встаёт на землю.
    pub phase: f64,
    /// Кругов шага в секунду.
    pub cadence: f64,
    /// Насколько ноги шагают, а не стоят.
    pub going: f64,
    /// Бег вместо шага: обе ноги бывают в воздухе.
    pub running: f64,
    /// Таз повёрнут от взгляда вправо: ноги идут по ходу, а корпус целится.
    pub turn: f64,
    /// Пятится: ноги шагают назад.
    pub backing: bool,
    /// Переступает на месте, догоняя взгляд.
    pub shuffling: f64,
    /// Наклон вперёд и вправо от разгона и поворотов, м/с.
    pub lean_ahead: f64,
    pub lean_aside: f64,
    pub air: f64,
    /// Насколько присел от удара о землю, м, и с какой скоростью приседает.
    pub dip: f64,
    pub dipping: f64,
    pub sinking: f64,
    /// Оружие у плеча, а не поперёк груди.
    pub ready: f64,
    /// Секунд с последнего выстрела.
    pub calm: f64,
    /// Вздрогнул от раны.
    pub hurt: f64,
    pub health: f64,
    /// Часы дыхания, с.
    pub time: f64,
    /// Прошлый взгляд.
    pub yaw: f64,
    /// Куда валится убитый: 1 вперёд, -1 назад.
    pub falls: f64,
}

/// Что известно о теле в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub vx: f64,
    pub vy: f64,
    /// Скорость вниз, м/с.
    pub sink: f64,
    pub yaw: f64,
    pub mode: Mode,
    pub stance: Stance,
    pub kick: f64,
    pub health: f64,
}

struct Range {
    from: f64,
    to: f64,
}

impl Range {
    fn share(&self, value: f64) -> f64 {
        smooth(clamp((value - self.from) / (self.to - self.from), 0.0, 1.0))
    }
}

const RUN: Range = Range { from: 2.0, to: 4.6 };
/// Быстрее этого оружие несут поперёк груди, если только что не стреляли.
const SPRINT: Range = Range { from: 4.4, to: 5.3 };
const SPRINT_CONE: f64 = 0.9;
const RAISED: f64 = 0.9;
/// Дальше таз от взгляда не отворачивается.
const TWIST: f64 = 1.08;
const BACK_ENTER: f64 = 2.0;
const BACK_LEAVE: f64 = 1.65;
const MOVING: f64 = 0.7;
/// В приседе шаги короче и чаще.
const CROUCHED: f64 = 1.35;
const PATIENCE: f64 = 0.85;
const SHUFFLE_RATE: f64 = 7.0;
const SHUFFLE_PACE: f64 = 1.7;
const SHUFFLE_DONE: f64 = 0.06;
const FALLING: Range = Range { from: 1.6, to: 3.4 };
const LANDING_STIFF: f64 = 190.0;
const LANDING_DAMPED: f64 = 19.0;
const LANDING_HIT: f64 = 0.75;
const LANDING_DEEPEST: f64 = 0.3;
const TICK: f64 = 0.008;

/// Сколько кругов шага в секунду на этой скорости: быстрее бежит в основном за счёт длины шага.
pub fn cadence_of(pace: f64) -> f64 {
    1.92 - 0.95 * exp(-pace / 3.0)
}

/// Какую долю круга ступня стоит на земле.
pub fn duty_of(running: f64) -> f64 {
    lerp(0.56, 0.24, running)
}

/// Куда тело движется относительно взгляда: 0 вперёд, вправо положительный.
pub fn course_of(body: &Body, yaw: f64) -> f64 {
    wrap_angle(atan2(body.vx, body.vy) - yaw)
}

fn number(is_true: bool) -> f64 {
    f64::from(u8::from(is_true))
}

fn is_gliding(stance: Stance) -> bool {
    matches!(stance, Stance::Slide | Stance::Ride)
}

impl Body {
    pub fn new(yaw: f64) -> Self {
        Self {
            vx: 0.0,
            vy: 0.0,
            pace: 0.0,
            phase: 0.0,
            cadence: 1.0,
            going: 0.0,
            running: 0.0,
            turn: 0.0,
            backing: false,
            shuffling: 0.0,
            lean_ahead: 0.0,
            lean_aside: 0.0,
            air: 0.0,
            dip: 0.0,
            dipping: 0.0,
            sinking: 0.0,
            ready: 1.0,
            calm: 10.0,
            hurt: 0.0,
            health: 100.0,
            time: 0.0,
            yaw,
            falls: -1.0,
        }
    }

    fn turn_hips(&mut self, &Seen { yaw, stance, .. }: &Seen, dt: f64) {
        self.turn = wrap_angle(self.turn - wrap_angle(yaw - self.yaw));
        self.yaw = yaw;
        if self.pace > MOVING {
            let course = course_of(self, yaw);
            self.backing = !is_gliding(stance) && course.abs() > if self.backing { BACK_LEAVE } else { BACK_ENTER };
            let along = if self.backing { course - sign(course) * PI } else { course };
            self.turn += (clamp(along, -TWIST, TWIST) - self.turn) * approach(dt, 9.0);
            self.shuffling *= exp(-dt * 10.0);
            return;
        }
        let is_late = self.turn.abs() > if self.shuffling > 0.2 { SHUFFLE_DONE } else { PATIENCE };
        self.shuffling += (number(is_late) - self.shuffling) * approach(dt, 14.0);
        if is_late {
            self.turn *= exp(-dt * SHUFFLE_RATE);
        }
        self.turn = clamp(self.turn, -1.4, 1.4);
    }

    fn land(&mut self, &Seen { sink, mode, .. }: &Seen, dt: f64) {
        let flying = if mode == Mode::Walk { FALLING.share(self.sinking.abs()) } else { 0.0 };
        let fell = self.sinking;
        self.sinking += (sink - self.sinking) * approach(dt, 22.0);
        if self.air > 0.4 && fell > 2.5 && sink < fell * 0.4 {
            self.dipping += min(fell, 9.0) * LANDING_HIT;
            self.air *= 0.3;
            self.sinking = 0.0;
        } else {
            self.air += (flying - self.air) * approach(dt, 13.0);
        }
        let mut left = dt;
        while left > 0.0 {
            let step = min(left, TICK);
            self.dipping -= (LANDING_STIFF * self.dip + LANDING_DAMPED * self.dipping) * step;
            self.dip = clamp(self.dip + self.dipping * step, -0.04, LANDING_DEEPEST);
            left -= TICK;
        }
    }

    fn carry(&mut self, &Seen { kick, yaw, stance, .. }: &Seen, dt: f64) {
        self.calm = if kick > 0.9 { 0.0 } else { self.calm + dt };
        let rushes = stance == Stance::Stand && self.calm > RAISED && course_of(self, yaw).abs() < SPRINT_CONE;
        let ready = if rushes { 1.0 - SPRINT.share(self.pace) } else { 1.0 };
        self.ready += (ready - self.ready) * approach(dt, if ready > self.ready { 16.0 } else { 7.0 });
    }

    /// Двигает тело на один кадр.
    pub fn step(&mut self, seen: &Seen, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        self.time += dt;
        self.vx += (seen.vx - self.vx) * approach(dt, 13.0);
        self.vy += (seen.vy - self.vy) * approach(dt, 13.0);
        self.pace = hypot(&[self.vx, self.vy]);

        let (ax, ay) = (seen.vx - self.vx, seen.vy - self.vy);
        let (s, c) = (sin(seen.yaw), cos(seen.yaw));
        self.lean_ahead += (clamp(ax * s + ay * c, -6.0, 6.0) - self.lean_ahead) * approach(dt, 7.0);
        self.lean_aside += (clamp(ax * c - ay * s, -6.0, 6.0) - self.lean_aside) * approach(dt, 7.0);

        self.turn_hips(seen, dt);
        self.land(seen, dt);
        self.carry(seen, dt);

        self.going += (number(!is_gliding(seen.stance)) * clamp(self.pace / 1.1, 0.0, 1.0) - self.going) * approach(dt, 14.0);
        self.running = RUN.share(self.pace);
        let hurry = if seen.stance == Stance::Crouch { CROUCHED } else { 1.0 };
        self.cadence += (cadence_of(self.pace) * hurry - self.cadence) * approach(dt, 12.0);
        let pace = max(self.cadence * clamp(self.pace / 0.5, 0.0, 1.0), SHUFFLE_PACE * self.shuffling);
        let way = if self.backing { -1.0 } else { 1.0 };
        self.phase = (self.phase + way * pace * dt * (1.0 - self.air * 0.75) + 1.0) % 1.0;

        self.falls = if self.running > 0.5 && !self.backing { 1.0 } else { -1.0 };
        if seen.health < self.health {
            self.hurt = min(1.0, self.hurt + (self.health - seen.health) / 30.0);
        }
        self.health = seen.health;
        self.hurt *= exp(-dt * 7.0);
    }
}
