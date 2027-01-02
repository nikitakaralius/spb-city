use std::f64::consts::PI;

use shared::js::{exp, hypot, min};
use shared::math::lerp;
use shared::motion::{Stance as SharedStance, approach};

use super::Movement;
use super::body::{Body, Seen};
use super::protocol::{Mode, Stance};

/// Как движется тот, кого ведёт другая игра. Доли от 0 до 1.
#[derive(Clone, Debug)]
pub struct Walking {
    pub phase: f64,
    /// Где его видно сейчас.
    pub shown: Option<Movement>,
    pub health: u8,
    /// Секунд после смерти, 0 у живого.
    pub dead: f64,
    pub pace: f64,
    /// Лежит на воздухе.
    pub prone: f64,
    /// Скорость вниз, м/с.
    pub sink: f64,
    pub crouched: f64,
    pub sliding: f64,
    /// На сколько метров ниже глаза и грудь.
    pub lowered: f64,
    /// Отдача оружия.
    pub kick: f64,
    /// Подробное движение тела, есть у игроков.
    pub body: Option<Body>,
}

/// Умер давно: падать и лить кровь поздно.
const LONG_AGO: f64 = 60.0;
const TOP_PACE: f64 = 9.0;
/// Быстрее не бегают: это игрока переставили.
const LEAP: f64 = 25.0;
const RUNNING: f64 = 3.0;
const KICK_FADE: f64 = 12.0;
const TURN_OVER: f64 = 6.0;
const SINK: f64 = 13.0;
const RUN_LENGTH: f64 = 2.7;
const WALK_LENGTH: f64 = 1.45;

fn share(is_true: bool) -> f64 {
    f64::from(u8::from(is_true))
}

impl Walking {
    pub fn new(health: u8, body: Option<Body>) -> Self {
        Self {
            phase: 0.0,
            shown: None,
            health,
            dead: if health > 0 { 0.0 } else { LONG_AGO },
            pace: 0.0,
            prone: 0.0,
            sink: 0.0,
            crouched: 0.0,
            sliding: 0.0,
            lowered: 0.0,
            kick: 0.0,
            body,
        }
    }

    /// Шаг, падение и отдача за кадр.
    pub fn step(&mut self, place: Movement, dt: f64) {
        let before = self.shown.filter(|_| dt > 0.0);
        let pace = before.map_or(0.0, |shown| hypot(&[place.x - shown.x, place.y - shown.y]) / dt);
        self.pace = min(TOP_PACE, self.pace + (pace - self.pace) * min(1.0, dt * 10.0));
        self.phase += (self.pace * dt * PI * 2.0) / if self.pace > RUNNING { RUN_LENGTH } else { WALK_LENGTH };
        self.prone += (share(place.mode == Mode::Fall) - self.prone) * min(1.0, dt * TURN_OVER);
        let sink = before.map_or(0.0, |shown| (shown.height - place.height) / dt);
        self.sink = lerp(self.sink, sink, approach(dt, SINK));
        self.crouched = lerp(self.crouched, share(matches!(place.stance, Stance::Crouch | Stance::Slide)), approach(dt, SINK));
        self.sliding = lerp(self.sliding, share(place.stance == Stance::Slide), approach(dt, SINK));
        self.lowered = self.crouched * lerp(SharedStance::Crouch.lowered(), SharedStance::Slide.lowered(), self.sliding);
        if let Some(body) = self.body.as_mut().filter(|_| self.health > 0) {
            let known = before.filter(|_| pace < LEAP);
            let seen = Seen {
                vx: known.map_or(0.0, |shown| (place.x - shown.x) / dt),
                vy: known.map_or(0.0, |shown| (place.y - shown.y) / dt),
                sink: known.map_or(0.0, |_| sink),
                yaw: place.yaw,
                mode: place.mode,
                stance: place.stance,
                kick: self.kick,
                health: self.health.into(),
            };
            body.step(&seen, dt);
        }
        self.shown = Some(place);
        self.dead = if self.health > 0 { 0.0 } else { self.dead + dt };
        self.kick *= exp(-dt * KICK_FADE);
    }
}
