//! Берега: пролёты железнодорожного моста и спуски к воде.

use super::grid::hash01;
use super::roads::Road;
use crate::js;
use crate::math::length2;

/// Ось Финляндского моста.
pub const RAILWAY_BRIDGE_LINE: [[f64; 2]; 2] = [[6071.0, -4020.0], [6517.0, -3528.0]];

/// Финляндский мост от берега до берега, расстояния вдоль оси от её начала.
#[derive(Clone, Debug, PartialEq)]
pub struct RailwayBridgeSpan {
    pub start: [f64; 2],
    pub direction: [f64; 2],
    pub start_along: f64,
    pub end_along: f64,
    pub span_count: u32,
    pub piers: Vec<f64>,
    pub half_width: f64,
}

impl RailwayBridgeSpan {
    /// Находит берега по карте воды и делит мост на пролёты около 62 метров.
    pub fn new(is_water: impl Fn(f64, f64) -> bool) -> Self {
        let [start, end] = RAILWAY_BRIDGE_LINE;
        let length = length2(end[0] - start[0], end[1] - start[1]);
        let direction = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
        let is_dry = |along: f64| !is_water(start[0] + direction[0] * along, start[1] + direction[1] * along);
        let (mut start_along, mut end_along) = (0.0, length);
        while start_along < length && is_dry(start_along) {
            start_along += 4.0;
        }
        while end_along > start_along && is_dry(end_along) {
            end_along -= 4.0;
        }
        start_along -= 14.0;
        end_along += 14.0;
        let span_count = js::round((end_along - start_along) / 62.0);
        let piers = (1..span_count as u32).map(|i| start_along + ((end_along - start_along) * f64::from(i)) / span_count).collect();
        Self { start, direction, start_along, end_along, span_count: span_count as u32, piers, half_width: 17.5 }
    }
}

/// Есть ли у ребра набережной спуск к воде: на длинных ребрах, не у моста, через раз. `outline`: точки подряд.
pub fn has_embankment_stairs<'a>(outline: &[f32], edge: usize, roads: impl IntoIterator<Item = &'a Road>) -> bool {
    let corner = |i: usize| [f64::from(outline[i * 2]), f64::from(outline[i * 2 + 1])];
    let (start, end) = (corner(edge), corner((edge + 1) % (outline.len() / 2)));
    if length2(end[0] - start[0], end[1] - start[1]) <= 64.0 || hash01(start[0], start[1]) >= 0.6 {
        return false;
    }
    let middle = [(start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0];
    let is_near = |road: &Road| {
        (1..road.point_count()).any(|i| {
            let (a, b) = (road.point(i - 1), road.point(i));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let along = ((middle[0] - a[0]) * dx + (middle[1] - a[1]) * dy) / js::or(dx * dx + dy * dy, 1.0);
            let t = js::clamp(along, 0.0, 1.0);
            length2(a[0] + dx * t - middle[0], a[1] + dy * t - middle[1]) < road.width / 2.0 + 16.0
        })
    };
    !roads.into_iter().any(|road| road.is_bridge && is_near(road))
}
