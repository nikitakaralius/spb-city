use shared::city::City;
use shared::math::length2;

use super::WallSegment;

/// Бортики дорог отрезками в плане: сквозь них не пройти.
pub fn curb_segments(city: &City) -> Vec<WallSegment> {
    let mut segments = Vec::new();
    for road in &city.roads {
        for curb in &road.curbs {
            let edge = |index: usize| {
                let previous = road.point(index.saturating_sub(1));
                let next = road.point((index + 1).min(road.point_count() - 1));
                let (dx, dy) = (next[0] - previous[0], next[1] - previous[1]);
                let scale = (length2(dx, dy) / road.width) * 2.0 * curb.side;
                let point = road.point(index);
                [point[0] - dy / scale, point[1] + dx / scale]
            };
            let mut index = curb.from as usize;
            while (index as f64) < curb.to {
                let (start, end) = (edge(index), edge(index + 1));
                let between = |t: f64| [0, 1].map(|axis| start[axis] + (end[axis] - start[axis]) * t);
                let from = between((curb.from - index as f64).max(0.0));
                segments.push(WallSegment::new(from, between((curb.to - index as f64).min(1.0))));
                index += 1;
            }
        }
    }
    segments
}
