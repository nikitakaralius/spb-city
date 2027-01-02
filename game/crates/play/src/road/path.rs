use shared::js::{atan2, hypot, max, min};
use shared::math::{clamp, wrap_angle};

use super::route::PathPoint;

const MILD: f64 = 0.3;
const SHARP: f64 = 1.5;
const FAST: f64 = 21.0;
const SLOW: f64 = 7.5;

fn pairs(points: &[PathPoint]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> {
    points.iter().zip(points.iter().skip(1)).map(|(from, to)| (from.place, to.place))
}

/// Место на пути через `reach` метров и направление пути в нём.
pub fn walk_path(points: &[PathPoint], reach: f64) -> ([f64; 2], [f64; 2]) {
    let mut left = reach;
    let last = points.len().saturating_sub(2);
    for (i, (from, to)) in pairs(points).enumerate() {
        let length = hypot(&[to[0] - from[0], to[1] - from[1]]);
        if length < 1e-6 {
            continue;
        }
        let way = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
        if left <= length || i == last {
            let along = min(left, length);
            return ([from[0] + way[0] * along, from[1] + way[1] * along], way);
        }
        left -= length;
    }
    (points[0].place, [0.0, 1.0])
}

/// Скорость, с которой ещё можно успеть затормозить перед поворотами пути.
pub fn corner_speed(points: &[PathPoint]) -> f64 {
    let (mut passed, mut allowed, mut before) = (0.0, f64::INFINITY, None);
    for (from, to) in pairs(points) {
        let heading = atan2(to[0] - from[0], to[1] - from[1]);
        let turn = before.map_or(0.0, |before: f64| wrap_angle(heading - before).abs());
        if turn > MILD {
            let share = clamp((turn - MILD) / (SHARP - MILD), 0.0, 1.0);
            let speed = FAST + (SLOW - FAST) * share.sqrt();
            allowed = min(allowed, (speed * speed + 2.0 * 6.0 * max(0.0, passed - 5.0)).sqrt());
        }
        passed += hypot(&[to[0] - from[0], to[1] - from[1]]);
        before = Some(heading);
    }
    allowed
}
