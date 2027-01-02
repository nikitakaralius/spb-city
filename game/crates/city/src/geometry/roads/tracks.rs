use shared::city::Road;
use shared::js::or;
use shared::math::{clamp01, length2};

use crate::tiles::CityPlan;

/// Рельсы плитки: место и высота.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackLine {
    pub points: Vec<[f64; 3]>,
    /// Линия идёт по мосту, точки на ней стоят чаще.
    pub is_raised: bool,
}

/// Отрезок моста, по которому могут идти рельсы.
struct DeckStrip {
    start: [f64; 2],
    step: [f64; 2],
    heights: [f64; 2],
    reach: f64,
}

fn points_of(line: &[f32]) -> impl Iterator<Item = [f64; 2]> {
    line.as_chunks::<2>().0.iter().map(|point| point.map(f64::from))
}

/// Есть ли рельсы трамвая ближе заданного расстояния.
pub fn is_near_track(plan: &CityPlan, tile: usize, [x, y]: [f64; 2], radius: f64) -> bool {
    let is_far = |a: f64, step: f64| a.min(a + step) > radius || a.max(a + step) < -radius;
    plan.tram_in(tile).any(|line| {
        points_of(line).zip(points_of(line).skip(1)).any(|(a, b)| {
            let (ax, ay, dx, dy) = (a[0] - x, a[1] - y, b[0] - a[0], b[1] - a[1]);
            if is_far(ax, dx) || is_far(ay, dy) {
                return false;
            }
            let t = clamp01(-(ax * dx + ay * dy) / (dx * dx + dy * dy + 1e-9));
            length2(ax + dx * t, ay + dy * t) < radius
        })
    })
}

/// Поднимает линии на высоту мостов, по которым они идут.
pub fn lift_tracks_onto_bridges<'a>(
    roads: impl IntoIterator<Item = &'a Road>,
    lines: impl IntoIterator<Item = &'a [f32]>,
) -> Vec<TrackLine> {
    let mut decks = Vec::new();
    for road in roads.into_iter().filter(|road| road.class > 0 && (road.class <= 4 || road.track_lift != 0.0)) {
        let Some(heights) = &road.heights else { continue };
        for i in (1..road.point_count()).filter(|&i| f64::from(heights[i - 1]) > 0.05 || f64::from(heights[i]) > 0.05) {
            let (start, end) = (road.point(i - 1), road.point(i));
            decks.push(DeckStrip {
                start,
                step: [end[0] - start[0], end[1] - start[1]],
                heights: [road.height(i - 1) + road.track_lift, road.height(i) + road.track_lift],
                reach: road.width / 2.0 + 3.0,
            });
        }
    }
    let flat = |line: &[f32]| TrackLine { points: points_of(line).map(|[x, y]| [x, y, 0.0]).collect(), is_raised: false };
    lines.into_iter().map(|line| lift_line(&decks, line).unwrap_or_else(|| flat(line))).collect()
}

fn lift_line(decks: &[DeckStrip], line: &[f32]) -> Option<TrackLine> {
    if decks.is_empty() {
        return None;
    }
    let source: Vec<[f64; 2]> = points_of(line).collect();
    let mut points = Vec::new();
    let mut is_raised = false;
    for (i, pair) in source.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = or(length2(dx, dy), 0.01);
        let candidates: Vec<&DeckStrip> = decks.iter().filter(|deck| deck.runs_along(a, b, length)).collect();
        let pieces = if candidates.is_empty() { 1.0 } else { (length / 3.0).ceil() };
        let is_last = i + 2 == source.len();
        for k in 0..pieces as usize + usize::from(is_last) {
            let (x, y) = (a[0] + (dx * k as f64) / pieces, a[1] + (dy * k as f64) / pieces);
            let height = height_at(&candidates, x, y);
            is_raised |= height > 0.02;
            points.push([x, y, if height > 0.02 { height + 0.05 } else { height }]);
        }
    }
    is_raised.then_some(TrackLine { points, is_raised })
}

impl DeckStrip {
    fn runs_along(&self, a: [f64; 2], b: [f64; 2], length: f64) -> bool {
        let Self { start, step, reach, .. } = *self;
        let along = (step[0] * (b[0] - a[0]) + step[1] * (b[1] - a[1])).abs();
        along > 0.85 * length * length2(step[0], step[1])
            && (0..2).all(|axis| {
                start[axis].max(start[axis] + step[axis]) + reach > a[axis].min(b[axis])
                    && start[axis].min(start[axis] + step[axis]) - reach < a[axis].max(b[axis])
            })
    }
}

/// Высота ближайшего настила. Если рядом другой чуть выше, берётся он.
fn height_at(decks: &[&DeckStrip], x: f64, y: f64) -> f64 {
    let mut nearest = f64::INFINITY;
    let mut height = 0.0;
    let mut under = Vec::new();
    for &&DeckStrip { start, step: [dx, dy], heights, reach } in decks {
        let t = ((x - start[0]) * dx + (y - start[1]) * dy) / (dx * dx + dy * dy + 1e-9);
        if !(-0.02..=1.02).contains(&t) {
            continue;
        }
        let t = clamp01(t);
        let distance = length2(start[0] + dx * t - x, start[1] + dy * t - y);
        let deck = heights[0] + (heights[1] - heights[0]) * t;
        if distance < reach - 1.5 {
            under.push(deck);
        }
        if distance < reach && distance < nearest {
            nearest = distance;
            height = deck;
        }
    }
    let limit = height + 0.12;
    under.into_iter().filter(|&deck| deck < limit).fold(height, f64::max)
}
