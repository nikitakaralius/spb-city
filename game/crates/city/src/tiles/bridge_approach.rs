use shared::city::TILE_SIZE;
use shared::landmarks::nevsky_bridge;

/// На съезде моста Александра Невского или его лестнице: туда ничего не ставят. `margin`: запас.
pub fn is_on_bridge_approach([x, y]: [f64; 2], margin: f64) -> bool {
    if (x - 4800.0).abs() > 220.0 || (y + 1350.0).abs() > 150.0 {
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
