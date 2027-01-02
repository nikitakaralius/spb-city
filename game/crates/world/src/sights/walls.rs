use shared::landmarks::nevsky_bridge::{deck_width, from_local};

use crate::physics::ground::WallSegment;

/// Перила и преграды моста Александра Невского.
pub fn bridge_walls() -> Vec<WallSegment> {
    let wall = |start: [f64; 2], end: [f64; 2]| WallSegment::new(from_local(start[0], start[1]), from_local(end[0], end[1]));
    let mut walls = Vec::new();
    for u in (0..156).step_by(6).map(f64::from) {
        for side in [-8.8, deck_width(u) + 8.8] {
            if u == 30.0 {
                walls.extend([wall([30.0, side], [30.8, side]), wall([33.6, side], [36.0, side])]);
            } else {
                walls.push(wall([u, side], [u + 6.0, side]));
            }
        }
    }
    let mut v = -8.8;
    while v < 26.0 {
        walls.push(WallSegment { top: 3.0, ..wall([0.2, v], [0.2, v + 5.85]) });
        v += 5.85;
    }
    for [outer, inner] in [[-9.0, -12.0], [26.5, 29.4]] {
        for u in (14..33).step_by(5).map(f64::from) {
            walls.push(wall([u, inner], [f64::min(34.0, u + 5.0), inner]));
        }
        walls.push(wall([34.0, outer], [34.0, inner]));
    }
    for u in (-600..0).step_by(6).map(f64::from) {
        for side in [-8.5, deck_width(u) + 8.5] {
            walls.push(WallSegment { bottom: 3.0, ..wall([u, side], [f64::min(0.2, u + 6.0), side]) });
        }
    }
    walls
}
