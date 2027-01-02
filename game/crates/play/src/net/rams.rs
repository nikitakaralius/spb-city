use std::collections::HashMap;

use indexmap::IndexMap;
use shared::js::hypot;

use super::protocol::{PlayerId, Ram, Rammed};
use super::track::Push;

/// Чья это машина. `officer`: 0 у самого игрока, иначе номер полицейской из погони за ним.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CarOwner {
    pub target: PlayerId,
    pub officer: u8,
}

/// Столько миллисекунд один и тот же удар могут заметить обе игры.
const SAME_BLOW: f64 = 300.0;
const WEAKEST: f64 = 0.5;

type Blow = (u8, CarOwner);

fn is_fresh(moments: &HashMap<Blow, f64>, blow: Blow, now: f64) -> bool {
    moments.get(&blow).is_some_and(|at| now - at < SAME_BLOW)
}

/// Удары между машинами, которые ведут разные игры. Каждая игра двигает только свои машины: удар считает сразу
/// и рассказывает о нём хозяину второй машины. Если хозяин заметил этот удар сам, рассказ ему не нужен.
/// Своя машина `car`: 0 у самого игрока, иначе номер полицейской из погони за ним.
#[derive(Clone, Debug, Default)]
pub struct Rams {
    noticed: HashMap<Blow, f64>,
    told: HashMap<Blow, f64>,
    waiting: IndexMap<Blow, Push>,
}

impl Rams {
    /// Об этом ударе уже рассказала вторая игра, считать его ещё раз не надо.
    pub fn is_settled(&self, car: u8, other: CarOwner, now: f64) -> bool {
        is_fresh(&self.told, (car, other), now)
    }

    /// Своя машина толкнула чужую. Чужую надо ещё и толкнуть на экране: `Peers::nudge` или `Officers::nudge`.
    pub fn struck(&mut self, car: u8, other: CarOwner, push: Push, now: f64) {
        let blow = (car, other);
        self.noticed.insert(blow, now);
        let all = self.waiting.entry(blow).or_default();
        *all = push + *all;
    }

    /// Удары, накопленные за кадр: о них надо рассказать.
    pub fn take(&mut self) -> Vec<Ram> {
        let strong = self.waiting.drain(..).filter(|(_, push)| hypot(&[push.x, push.y]) > WEAKEST);
        let told = strong.map(|((car, CarOwner { target, officer }), Push { x, y, spin })| Ram {
            car,
            target,
            officer,
            x: x as f32,
            y: y as f32,
            spin: spin as f32,
        });
        told.collect()
    }

    /// Чужая игра рассказала об ударе. Ответ: какую свою машину толкнуть и как, если этот удар ещё не посчитан.
    pub fn receive(&mut self, rammed: &Rammed, now: f64) -> Option<(u8, Push)> {
        let blow = (rammed.officer, CarOwner { target: rammed.by, officer: rammed.car });
        if is_fresh(&self.noticed, blow, now) {
            return None;
        }
        self.told.insert(blow, now);
        Some((rammed.officer, Push { x: rammed.x.into(), y: rammed.y.into(), spin: rammed.spin.into() }))
    }
}
