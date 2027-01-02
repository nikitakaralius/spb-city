use shared::city::TILE_SIZE;
use shared::js::{max, min};
use shared::landmarks::nevsky_bridge;

fn is_far([x, y]: [f64; 2]) -> bool {
    (x - 4800.0).abs() > 220.0 || (y + 1350.0).abs() > 150.0
}

/// На съезде моста Александра Невского или его лестнице: туда ничего не ставят. `margin`: запас.
pub fn is_on_bridge_approach([x, y]: [f64; 2], margin: f64) -> bool {
    if is_far([x, y]) {
        return false;
    }
    let [u, v] = nevsky_bridge::to_local(x, y);
    let is_within =
        |[from, to]: [f64; 2], [left, right]: [f64; 2]| u > from - margin && u < to + margin && v > left - margin && v < right + margin;
    is_within([-58.0, 172.0], [-9.3, 26.8]) || is_within([12.5, 34.4], [-12.2, 29.6])
}

/// Есть ли на плитке с углом `origin` часть съезда.
pub fn touches_bridge_approach([left, bottom]: [f64; 2]) -> bool {
    left < 4960.0 && left + TILE_SIZE > 4600.0 && bottom < -1200.0 && bottom + TILE_SIZE > -1480.0
}

/// Провода и ветки под съездом опускаются, чтобы не торчать сквозь настил.
pub fn cap_height_near_bridge([x, y]: [f64; 2], height: f64) -> f64 {
    if height > 6.7 || is_far([x, y]) {
        return height;
    }
    let [u, v] = nevsky_bridge::to_local(x, y);
    let distance = [-58.0 - u, u, -9.0 - v, v - 26.4].into_iter().fold(0.0, max);
    min(height, 4.6 + max(0.0, distance - 0.5) * 0.07)
}
