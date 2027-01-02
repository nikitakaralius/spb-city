//! Переходы, знаки у них и предписанные знаки дороги. Переход, его столбы и разрыв в разметке стоят от одной середины.

use std::collections::HashMap;

use super::painter::{CrossingSpan, Mark, MarkKind, StreetLayer, is_on_crossing};
use super::posts::{PostGroup, PostKind, PostSite};
use super::rules::Crossing;
use super::signs::RoadSignFace;
use crate::city::Road;
use crate::js::{atan2, clamp, cos, hypot, max, min, or, sign, sin};

/// Разрывы разметки у переходов: место и радиус.
pub fn crossing_gaps<'a>(roads: impl IntoIterator<Item = &'a Road>) -> Vec<[f64; 3]> {
    let crossings = roads.into_iter().flat_map(|road| &road.controls.crossings);
    crossings.map(|crossing| [crossing.x, crossing.y, crossing.span / 2.0 + 0.75]).collect()
}

/// Попадает ли столб на проезжую часть на той же высоте: улица под мостом ему не мешает.
pub fn is_on_road<'a>(roads: impl IntoIterator<Item = &'a Road>, x: f64, y: f64, height: f64) -> bool {
    roads.into_iter().filter(|road| road.class <= 5).any(|road| {
        let reach = road.width / 2.0 + 0.5;
        (1..road.point_count()).any(|j| {
            let (from, to) = (road.point(j - 1), road.point(j));
            let (u, v) = (to[0] - from[0], to[1] - from[1]);
            let (a, b) = (x - from[0], y - from[1]);
            let k = clamp((a * u + b * v) / or(u * u + v * v, 1.0), 0.0, 1.0);
            let (dx, dy) = (a - u * k, b - v * k);
            dx * dx + dy * dy < reach * reach && (road.height(j - 1) * (1.0 - k) + road.height(j) * k - height).abs() < 3.0
        })
    })
}

/// Виден ли светофор в этой точке едущему в сторону `direction`.
pub fn signal_faces(road: &Road, x: f64, y: f64, direction: i8) -> bool {
    let signal = road.controls.signals.iter().find(|signal| hypot(&[x - signal.x, y - signal.y]) < 0.65);
    signal.is_none_or(|signal| signal.direction == direction)
}

/// Переход: номер дороги и место в её списке.
type CrossingId = (usize, usize);

/// Две половины одного перехода на встречных дорогах: до какого сдвига от оси доходит каждая, чтобы не лечь друг на друга.
fn shared_crossing_ends(roads: &[&Road]) -> HashMap<CrossingId, f64> {
    let mut ends: HashMap<CrossingId, f64> = HashMap::new();
    let by_index: HashMap<usize, &Road> = roads.iter().map(|&road| (road.index, road)).collect();
    let direction_of = |road: &Road| f64::from(road.rules.as_ref().and_then(|rules| rules.direction).unwrap_or(0));
    for &road in roads {
        let lines = road.rules.as_ref().and_then(|rules| rules.lines.as_ref());
        let mut peers: Vec<usize> = lines.into_iter().flat_map(|lines| &lines.seams).map(|seam| seam.peer).collect();
        peers.sort_unstable();
        peers.dedup();
        for other in peers.iter().filter_map(|peer| by_index.get(peer)) {
            for (i, a) in road.controls.crossings.iter().enumerate() {
                for (j, b) in other.controls.crossings.iter().enumerate() {
                    if (a.z - b.z).abs() > 0.1 {
                        continue;
                    }
                    let (dx, dy, ex, ey) = (cos(a.angle), sin(a.angle), cos(b.angle), sin(b.angle));
                    let dot = dx * ex + dy * ey;
                    if dot.abs() < 0.99 {
                        continue;
                    }
                    let length = (2.0 + 2.0 * dot.abs()).sqrt();
                    let (u, v) = ((dx + sign(dot) * ex) / length, (dy + sign(dot) * ey) / length);
                    let (x, y) = (b.x - a.x, b.y - a.y);
                    let side = u * y - v * x;
                    let distance = side.abs();
                    if (x * u + y * v).abs() > (a.span + b.span) / 2.0 || distance < 3.0 || distance >= (road.width + other.width) / 2.0 {
                        continue;
                    }
                    if sign(side) != direction_of(road) || -sign(side) * sign(dot) != direction_of(other) {
                        continue;
                    }
                    let (skew, align) = ((dx * v - dy * u).abs(), length / 2.0);
                    let middle = (road.width - other.width) / 4.0;
                    let mut fit = |id: CrossingId, crossing: &Crossing, width: f64| {
                        let end = ends.entry(id).or_insert(f64::INFINITY);
                        *end = min(*end, (width - skew * crossing.span / 2.0 - 0.05) / align);
                    };
                    fit((road.index, i), a, distance / 2.0 + middle);
                    fit((other.index, j), b, distance / 2.0 - middle);
                }
            }
        }
    }
    ends
}

/// Место и направление, против которого смотрит знак.
struct Mount {
    at: [f64; 3],
    direction: [f64; 2],
    /// Сколько отступить навстречу водителю и сколько ещё можно.
    back: f64,
    space: f64,
}

/// Места сдвигаются только навстречу водителю и к тротуару, на другую сторону улицы знак не уходит.
fn mount(layer: &StreetLayer, road: &Road, kind: PostKind, place: Mount) -> Option<PostGroup> {
    let Mount { at: [x, y, height], direction: [dx, dy], back, space } = place;
    let mut options = vec![];
    let mut step = 0.0;
    while step <= space + 0.001 {
        let shift = back + step;
        step += 0.8;
        for side in [0.82, 1.32] {
            if kind != PostKind::CrossingSign && is_on_crossing(road, x - dx * shift, y - dy * shift, 0.4) {
                continue;
            }
            let offset = road.width / 2.0 + side;
            let (east, north) = (x + dy * offset - dx * shift, y - dx * offset - dy * shift);
            if !(layer.is_blocked)(east, north, height) {
                options.push(PostSite { kind, x: east, y: north, height, yaw: atan2(-dx, dy), phase: 0.0 });
            }
        }
    }
    PostGroup::new(options)
}

/// Рисует переходы плитки, отдаёт места для их знаков и для знаков из правил.
pub fn paint_controls(layer: &StreetLayer, paint: &mut dyn FnMut(Mark)) -> Vec<PostGroup> {
    let ends = shared_crossing_ends(layer.roads);
    let mut posts = vec![];
    for &road in layer.roads {
        let direction = match road.rules.as_ref().and_then(|rules| rules.direction) {
            Some(direction) => direction,
            None => i8::from(road.is_one_way),
        };
        for (i, crossing) in road.controls.crossings.iter().enumerate() {
            let &Crossing { x, y, z: height, angle, span, slope, .. } = crossing;
            let (dx, dy) = (cos(angle), sin(angle));
            let (half_width, half_length) = (road.width / 2.0 - 0.22, span / 2.0);
            let [mut low, mut high] = match layer.curb {
                Some(curb) => curb(CrossingSpan { x, y, height, dx, dy, half_length, half_width }),
                None => [-half_width, half_width],
            };
            if let Some(&end) = ends.get(&(road.index, i)) {
                if direction > 0 {
                    high = min(high, end);
                } else {
                    low = max(low, -end);
                }
            }
            if high - low > 0.5 {
                let corner = |along: f64, across: f64| [x + dx * along - dy * across, y + dy * along + dx * across, height + slope * along];
                let points = [corner(-half_length, low), corner(half_length, low), corner(half_length, high), corner(-half_length, high)];
                let kind = MarkKind::Crossing { across: [low, low, high, high], is_yellow: crossing.yellow != 0, anchor: [x, y] };
                paint(Mark { points: &points, road, kind });
            }
            let directions: &[i8] = if direction != 0 { &[direction] } else { &[1, -1] };
            for d in directions.iter().map(|&d| f64::from(d)) {
                let place = Mount { at: [x, y, height], direction: [d * dx, d * dy], back: half_length + 0.5, space: 3.2 };
                posts.extend(mount(layer, road, PostKind::CrossingSign, place));
            }
        }
        for sign in &road.controls.signs {
            let Some(face) = RoadSignFace::parse(&sign.key) else { continue };
            let direction = [cos(sign.angle), sin(sign.angle)];
            let place = Mount { at: [sign.x, sign.y, sign.z], direction, back: 0.0, space: sign.space };
            posts.extend(mount(layer, road, PostKind::Sign(face), place));
        }
    }
    posts
}
