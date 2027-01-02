//! Что и когда рассказывать серверу о себе и своей полиции.

use indexmap::IndexMap;
use shared::js::hypot;
use shared::math::wrap_angle;

use super::Movement;
use super::protocol::{Motion, Officer};
use super::track::{is_same_way, jump_of};

const EVERY: f64 = 50.0;
const REMIND: f64 = 500.0;
const LONG_GAP: f64 = 300.0;
const FORCE_EVERY: f64 = 100.0;
/// Кадр приходит чуть раньше или позже ровного срока.
const SLACK: f64 = 5.0;

/// Дополняет место временем и скоростью от прошлого места. `time`: сколько миллисекунд прошло.
pub fn with_speed(from: Option<&Movement>, to: &Movement, time: f64, at: f64) -> Movement {
    let still = Movement { at, vx: 0.0, vy: 0.0, spin: 0.0, ..*to };
    let Some(from) = from else { return still };
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    if !is_same_way(from.mode, to.mode) || time > LONG_GAP || hypot(&[dx, dy]) > jump_of(to.mode) {
        return still;
    }
    let seconds = time / 1000.0;
    Movement { vx: dx / seconds, vy: dy / seconds, spin: wrap_angle(to.yaw - from.yaw) / seconds, ..still }
}

fn is_same_place(a: &Movement, b: &Movement) -> bool {
    let spot = |one: &Movement| Movement { at: 0.0, vx: 0.0, vy: 0.0, spin: 0.0, ..*one };
    spot(a) == spot(b)
}

/// Решает, когда и что рассказать серверу о своём движении. Стоящий на месте напоминает о себе реже.
#[derive(Clone, Debug, Default)]
pub struct OwnReport {
    last: Option<(f64, Movement)>,
    is_resting: bool,
}

impl OwnReport {
    /// Движение для отправки или ничего, если рассказывать пока нечего. Скорость и время в `place` не важны.
    /// `now` по своим часам, `at` по часам сервера.
    pub fn report(&mut self, place: &Movement, now: f64, at: f64) -> Option<Movement> {
        let time = self.last.map_or(f64::INFINITY, |(before, _)| now - before);
        if time < EVERY - SLACK {
            return None;
        }
        let is_same = self.last.is_some_and(|(_, last)| is_same_place(&last, place));
        if is_same && self.is_resting && time < REMIND {
            return None;
        }
        let told = with_speed(self.last.as_ref().map(|(_, last)| last), place, time, at);
        self.last = Some((now, *place));
        self.is_resting = is_same;
        Some(told)
    }

    pub fn forget(&mut self) {
        self.last = None;
    }
}

/// Полицейский, который гонится за этим игроком, без скорости и времени.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReportedOfficer {
    pub number: u8,
    pub health: u8,
    pub place: Movement,
}

/// Рассказывает серверу о полиции, которая гонится за этим игроком.
#[derive(Clone, Debug, Default)]
pub struct ForceReport {
    last: f64,
    is_started: bool,
    places: IndexMap<u8, Movement>,
}

impl ForceReport {
    /// Пора ли рассказывать: список полицейских нужен только тогда.
    pub fn is_due(&self, now: f64) -> bool {
        !self.is_started || now - self.last >= FORCE_EVERY - SLACK
    }

    /// Что отправить. Пустой список отправляется один раз, когда полиция пропала.
    pub fn report(&mut self, officers: &[ReportedOfficer], now: f64, at: f64) -> Option<Vec<Officer>> {
        if !self.is_due(now) || (officers.is_empty() && self.places.is_empty()) {
            return None;
        }
        let time = if self.is_started { now - self.last } else { f64::INFINITY };
        let moving = officers.iter().map(|&ReportedOfficer { number, health, place }| Officer {
            number,
            health,
            motion: Motion::from(&with_speed(self.places.get(&number), &place, time, at)),
        });
        let moving = moving.collect();
        (self.last, self.is_started) = (now, true);
        self.places = officers.iter().map(|officer| (officer.number, officer.place)).collect();
        Some(moving)
    }
}
