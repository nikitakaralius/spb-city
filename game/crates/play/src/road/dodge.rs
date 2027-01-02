use shared::js::{hypot, max, or};
use shared::math::clamp;

use super::route::PathPoint;

/// Что объехать: место и половина ширины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

/// Препятствие относительно пути: `side` вбок от него, `along` метров вперёд.
#[derive(Clone, Copy)]
struct PathMark {
    side: f64,
    along: f64,
    size: f64,
}

fn mark_on_path(points: &[PathPoint], &Obstacle { x, y, size }: &Obstacle, reach: f64) -> Option<PathMark> {
    let mut passed = 0.0;
    let mut best: Option<PathMark> = None;
    for (from, to) in points.iter().zip(points.iter().skip(1)) {
        if passed >= reach {
            break;
        }
        let (from, to) = (from.place, to.place);
        let length = or(hypot(&[to[0] - from[0], to[1] - from[1]]), 1e-6);
        let way = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
        let along = (x - from[0]) * way[0] + (y - from[1]) * way[1];
        let side = (x - from[0]) * way[1] - (y - from[1]) * way[0];
        let is_beside = along > -2.0 && along < length + 2.0 && side.abs() < 12.0;
        if is_beside && best.is_none_or(|best| side.abs() < best.side.abs()) {
            best = Some(PathMark { side, along: passed + along, size });
        }
        passed += length;
    }
    best
}

/// Какое смещение от оси пути хочется, какое сейчас и какое возможно.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub room: f64,
    pub wish: f64,
    pub current: f64,
}

/// Выбирает смещение от оси пути, при котором меньше всего мешают препятствия.
pub fn dodge(points: &[PathPoint], obstacles: &[Obstacle], reach: f64, Lane { room, wish, current }: Lane) -> f64 {
    let marks = obstacles.iter().filter_map(|obstacle| mark_on_path(points, obstacle, reach));
    let marks: Vec<PathMark> = marks.filter(|mark| mark.along > 1.0 && mark.along < reach).collect();
    let (mut choice, mut cheapest) = (clamp(wish, -room, room), f64::INFINITY);
    let mut offset = -room;
    while offset <= room + 0.01 {
        let mut cost = (offset - wish).abs() * 0.12 + (offset - current).abs() * 0.1;
        for &PathMark { side, along, size } in &marks {
            cost += clamp((size + 1.3 - (side - offset).abs()) / 0.8, 0.0, 1.0) * (2.5 - (along / reach) * 1.5);
        }
        if cost < cheapest {
            (choice, cheapest) = (offset, cost);
        }
        offset += max(0.5, room / 5.0);
    }
    choice
}
