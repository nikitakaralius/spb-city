//! Сколько на дороге полос в одну сторону и где они проходят.

use shared::city::Road;
use shared::js::{self, max, min};
use shared::traffic::{ParkingSides, parking_sides};

/// Полосы в одну сторону, стоянка у тротуара их отнимает.
pub fn lanes_per_direction(road: &Road) -> u32 {
    let parking = parking_sides(road);
    let lane_count = if road.lane_count != 0 { f64::from(road.lane_count) } else { js::round(road.width / 3.5) };
    let nominal = max(1.0, (lane_count / if road.is_one_way { 1.0 } else { 2.0 }).trunc());
    let count = match parking {
        ParkingSides::Nowhere if road.is_one_way => nominal,
        ParkingSides::Nowhere => max(1.0, min(nominal, 1.0 + ((road.width / 2.0 - 2.95) / 3.4).floor())),
        ParkingSides::Both => {
            let free = if road.is_one_way { (road.width - 6.3) / 3.2 } else { (road.width / 2.0 - 4.15) / 3.1 };
            min(nominal, 1.0 + (free + 0.02).floor())
        }
        ParkingSides::Left | ParkingSides::Right if road.is_one_way && road.width >= 7.0 => min(2.0, nominal),
        ParkingSides::Left | ParkingSides::Right => 1.0,
    };
    count as u32
}

/// Сдвиг полосы от оси дороги влево по порядку точек. Полоса 0 самая правая.
pub fn lane_offset(road: &Road, direction: i8, lane: f64) -> f64 {
    let d = f64::from(direction);
    let parking = parking_sides(road);
    let half_width = road.width / 2.0;
    let side = match parking {
        ParkingSides::Nowhere => {
            return if road.rules.as_ref().is_some_and(|rules| rules.lanes.is_some()) {
                road.lane_offset(direction, lane)
            } else if road.is_one_way {
                -(half_width - 1.7 - lane * min(3.4, road.width / f64::from(lanes_per_direction(road))))
            } else if road.width < 7.0 {
                -1.6 * d
            } else {
                -(half_width - 1.8 - lane * 3.4) * d
            };
        }
        ParkingSides::Both if road.is_one_way => return -(half_width - 3.15 - lane * 3.2),
        ParkingSides::Both => return -(half_width - 3.15 - lane * 3.1) * d,
        ParkingSides::Left => 1.0,
        ParkingSides::Right => -1.0,
    };
    let beside_parking = half_width - 3.1;
    let free_side = max(beside_parking - 3.4, 1.6 - half_width);
    if road.is_one_way && lanes_per_direction(road) < 2 {
        return side * if road.width < 7.0 { free_side } else { (free_side + beside_parking) / 2.0 };
    }
    let lane_side = if !road.is_one_way {
        -d
    } else if lane != 0.0 {
        1.0
    } else {
        -1.0
    };
    side * if lane_side == side { beside_parking } else { free_side }
}
