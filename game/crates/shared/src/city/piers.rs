//! Опоры мостов: где их быть не должно и какие мосты держатся на своих.

use super::decode::City;
use super::roads::Road;
use crate::math::length2;

/// Место и радиус. Последнее: запрет для любых дорог, а не только для магистралей.
const ZONES_WITHOUT_PIERS: [([f64; 2], f64, bool); 5] = [
    ([-5856.5, -2175.5], 306.0, false),
    ([-5542.0, 3057.5], 226.0, false),
    ([9874.0, -9484.0], 285.0, false),
    ([4668.0, 408.0], 62.0, true),
    ([4856.0, 397.0], 62.0, true),
];

pub fn is_pier_excluded(road: &Road, x: f64, y: f64) -> bool {
    ZONES_WITHOUT_PIERS
        .iter()
        .any(|&([zone_x, zone_y], radius, is_for_all)| (is_for_all || road.class == 0) && length2(x - zone_x, y - zone_y) < radius)
}

/// Троицкий мост вместе со своими тротуарами: у них названия нет, они узнаются по длине и месту.
pub fn is_troitsky_bridge(city: &City, road: &Road) -> bool {
    if !road.is_bridge {
        return false;
    }
    if road.name_index > 0 && city.names[road.name_index - 1] == "Троицкий мост" {
        return true;
    }
    if road.class != 6 || !road.is_over_water || road.points.len() <= 40 {
        return false;
    }
    let (start, end) = (road.first_point(), road.last_point());
    let middle = [(start[0] + end[0]) / 2.0 - 651.0, (start[1] + end[1]) / 2.0 - 1081.0];
    (length2(end[0] - start[0], end[1] - start[1]) - 554.0).abs() < 6.0 && length2(middle[0], middle[1]) < 25.0
}
