//! Провода троллейбусов над широкими улицами.

use shared::city::Road;
use shared::js::clamp;
use shared::math::{length2, lerp};

/// Улица, над которой висят провода.
pub fn has_wires(road: &Road) -> bool {
    (1..3).contains(&road.class) && road.width >= 10.0 && !road.is_short_network
}

/// Пара проводов над точкой: середина и смещение до провода.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WirePair {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub side: [f64; 2],
}

/// Провода над полосой рядом с точкой, нет: штангам не за что зацепиться.
pub fn wires_near(road: &Road, x: f64, y: f64) -> Option<WirePair> {
    if !has_wires(road) {
        return None;
    }
    let mut best_distance = 1e9;
    let mut nearest = None;
    for i in 0..road.point_count() - 1 {
        let (start, end) = (road.point(i), road.point(i + 1));
        let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
        let length_squared = dx * dx + dy * dy;
        if length_squared < 0.04 {
            continue;
        }
        let t = clamp(((x - start[0]) * dx + (y - start[1]) * dy) / length_squared, 0.0, 1.0);
        let (near_x, near_y) = (start[0] + dx * t, start[1] + dy * t);
        let distance = length2(near_x - x, near_y - y);
        if distance < best_distance {
            best_distance = distance;
            let length = length_squared.sqrt();
            let height = if road.heights.is_some() { lerp(road.height(i), road.height(i + 1), t) } else { 0.0 };
            nearest = Some(([near_x, near_y], [dx / length, dy / length], height));
        }
    }
    let ([center_x, center_y], [dx, dy], height) = nearest.filter(|_| best_distance <= 18.0)?;
    let side = -(x - center_x) * dy + (y - center_y) * dx;
    let lane_offset = road.width / 2.0 - 3.4;
    let offset = if !road.is_one_way && side < 0.0 { -lane_offset } else { lane_offset };
    ((side - offset).abs() <= 3.4).then_some(WirePair {
        x: center_x - dy * offset,
        y: center_y + dx * offset,
        height: height + 5.58,
        side: [-dy * 0.3, dx * 0.3],
    })
}
