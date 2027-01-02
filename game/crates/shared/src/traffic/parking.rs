//! С какой стороны улицы можно стоять.

use crate::city::{Road, hash01};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParkingSides {
    Nowhere,
    /// Слева по порядку точек.
    Left,
    /// Справа по порядку точек.
    Right,
    Both,
}

impl ParkingSides {
    /// Стороны: 1 слева, -1 справа. Первой идёт левая.
    pub fn sides(self) -> &'static [f64] {
        match self {
            Self::Nowhere => &[],
            Self::Left => &[1.0],
            Self::Right => &[-1.0],
            Self::Both => &[1.0, -1.0],
        }
    }
}

/// Стоят только на улицах второго и третьего класса: широких, на земле и без разметки на несколько полос.
pub fn parking_sides(road: &Road) -> ParkingSides {
    let has_lanes = road.rules.as_ref().is_some_and(|rules| {
        let has_turns = [&rules.turn_forward, &rules.turn_backward].into_iter().flatten().any(|turns| !turns.is_empty());
        rules.lanes.is_some() && (road.lane_count > 1 || has_turns)
    });
    let narrowest = if road.is_one_way { 5.4 } else { 7.0 };
    if has_lanes || !(2..=3).contains(&road.class) || road.heights.is_some() || road.width < narrowest {
        ParkingSides::Nowhere
    } else if road.width >= 10.0 {
        ParkingSides::Both
    } else if road.is_one_way || hash01(road.index as f64, 77.0) < 0.5 {
        ParkingSides::Right
    } else {
        ParkingSides::Left
    }
}
