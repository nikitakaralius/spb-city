//! Граница круга: стена в городе, круги на миникарте и на карте, холод снаружи.

mod maps;
mod wall;

use super::round::{BattleRound, PlanePlace, Ring};
use crate::net::protocol::Phase;
pub use maps::{CityMap, draw_big, draw_mini, flight_ends, mini_place};
pub use wall::{WallLayer, wall_index, wall_points};

/// Ближайшее к игроку место внутри круга. Для того, кто уже внутри, это он сам.
pub fn nearest_inside([x, y]: [f64; 2], circle: &Ring) -> [f64; 2] {
    let away = circle.away([x, y]);
    if away <= circle.radius {
        return [x, y];
    }
    let share = circle.radius / away;
    [circle.x + (x - circle.x) * share, circle.y + (y - circle.y) * share]
}

/// Куда идти, чтобы оказаться в круге, если игрок ещё не в нём.
pub fn way_inside(player: [f64; 2], circle: &Ring) -> Option<[f64; 2]> {
    (circle.away(player) > circle.radius).then(|| nearest_inside(player, circle))
}

/// Следующий круг или `None`, когда нынешний уже дошёл до него.
pub fn next_circle(round: &BattleRound, now: f64) -> Option<Ring> {
    let (circle, next) = (round.circle(now)?, Ring::from(&round.data()?.zone.to));
    let is_same = circle.away(next.center()) < 1.0 && (circle.radius - next.radius).abs() < 1.0;
    (!is_same).then_some(next)
}

fn shown_circle(round: &BattleRound, now: f64) -> Option<Ring> {
    matches!(round.phase(), Some(Phase::Flight | Phase::Fight)).then(|| round.circle(now)).flatten()
}

/// Что показать на картах.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneView {
    pub player: [f64; 2],
    pub yaw: f64,
    pub circle: Ring,
    pub next: Option<Ring>,
    /// Куда идти, чтобы круг не догнал. `None`: игрок уже там.
    pub way: Option<[f64; 2]>,
    /// Самолёт, начало и конец его пути.
    pub plane: Option<(PlanePlace, [[f64; 2]; 2])>,
}

impl ZoneView {
    pub fn new(round: &BattleRound, player: [f64; 2], yaw: f64, now: f64) -> Option<Self> {
        let circle = shown_circle(round, now)?;
        let (next, plane) = (next_circle(round, now), round.plane(now));
        let is_staying = round.result().is_some() || plane.is_some();
        let way = if is_staying { None } else { way_inside(player, next.as_ref().unwrap_or(&circle)) };
        let plane = plane.zip(round.data().map(|data| flight_ends(&data.flight)));
        Some(Self { player, yaw, circle, next, way, plane })
    }
}

/// Круг, который рисует стена.
pub fn wall_circle(round: &BattleRound, now: f64) -> Option<Ring> {
    shown_circle(round, now)
}

/// Игрок снаружи круга: по краям экрана голубоватая пелена.
pub fn is_cold(round: &BattleRound, player: [f64; 2], now: f64) -> bool {
    round.result().is_none() && round.is_outside(player, now)
}
