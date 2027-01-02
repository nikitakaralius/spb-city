use shared::city::Road;
use shared::math::length2;

/// Прямой кусок дороги.
#[derive(Clone, Copy, Debug)]
pub struct RoadSegment {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub half_width: f64,
    pub class: u8,
}

/// Куски всех дорог, кроме пешеходных.
pub fn road_segments<'a>(roads: impl IntoIterator<Item = &'a Road>) -> Vec<RoadSegment> {
    let segments_of = |road: &'a Road| {
        (1..road.point_count()).map(|i| RoadSegment {
            from: road.point(i - 1),
            to: road.point(i),
            half_width: road.width / 2.0,
            class: road.class,
        })
    };
    roads.into_iter().filter(|road| road.class <= 5).flat_map(segments_of).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NearRoad {
    /// До края дороги, на самой дороге меньше нуля.
    pub distance: f64,
    pub class: u8,
}

/// Ближайшая дорога, до края которой меньше `max_distance`.
pub fn nearest_road(segments: &[RoadSegment], x: f64, y: f64, max_distance: f64) -> Option<NearRoad> {
    let mut nearest = None;
    let mut best = max_distance;
    for segment in segments {
        let [ax, ay] = segment.from;
        let (dx, dy) = (segment.to[0] - ax, segment.to[1] - ay);
        let t = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy + 0.000001);
        let t = t.clamp(0.0, 1.0);
        let distance = length2(ax + dx * t - x, ay + dy * t - y) - segment.half_width;
        if distance < best {
            best = distance;
            nearest = Some(NearRoad { distance, class: segment.class });
        }
    }
    nearest
}
