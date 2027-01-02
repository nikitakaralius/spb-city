//! Обрезка разметки: полосы краски не заходят на рельсы, под мосты со своей разметкой, на чужие полосы и друг на друга.
//!
//! Дороги и рельсы выходят за плитку на 30 метров. Куски короткие, а порядок от плитки не зависит,
//! поэтому соседние плитки режут общую полосу одинаково.

use std::collections::HashMap;

use super::lines::{StripRole, Stripe};
use super::painter::{Mark, MarkKind};
use super::rules::CenterLine;
use crate::city::Road;
use crate::js::{self, hypot, max, min};

const CELL: f64 = 32.0;

/// Мост, который строится отдельной моделью: концы оси, полуширина, запас за концами.
#[derive(Clone, Copy, Debug)]
pub struct BridgeDeck {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub half_width: f64,
    pub runout: f64,
}

/// Отрезок на земле: начало, конец, длина и направление.
#[derive(Clone, Copy, Debug)]
pub(super) struct Segment {
    x: f64,
    y: f64,
    height: f64,
    end_x: f64,
    end_y: f64,
    length: f64,
    dx: f64,
    dy: f64,
    dz: f64,
}

impl Segment {
    fn new([x, y, height]: [f64; 3], [end_x, end_y, end_height]: [f64; 3]) -> Option<Self> {
        let length = hypot(&[end_x - x, end_y - y]);
        (length >= 0.01).then_some(Self {
            x,
            y,
            height,
            end_x,
            end_y,
            length,
            dx: (end_x - x) / length,
            dy: (end_y - y) / length,
            dz: (end_height - height) / length,
        })
    }

    fn dot(&self, other: &Self) -> f64 {
        self.dx * other.dx + self.dy * other.dy
    }

    /// Какой кусок этого отрезка, в метрах, накрыт полосой вокруг другого.
    fn overlap(&self, other: &Self, band: Band) -> Option<[f64; 2]> {
        let (x, y) = (self.x - other.x, self.y - other.y);
        let along = x * other.dx + y * other.dy;
        let dot = self.dot(other);
        let (mut low, mut high) = (0.0, self.length);
        let mut bound = |v: f64, d: f64, least: f64, most: f64| {
            if d.abs() < 1e-8 {
                return v >= least && v <= most;
            }
            let (a, b) = ((least - v) / d, (most - v) / d);
            low = max(low, min(a, b));
            high = min(high, max(a, b));
            high - low > 0.001
        };
        let Band { pad, half_width, side, height } = band;
        let is_hit = bound(along, dot, -pad, other.length + pad)
            && bound(y * other.dx - x * other.dy, self.dy * other.dx - self.dx * other.dy, side - half_width, side + half_width)
            && bound(self.height - other.height - along * other.dz, self.dz - dot * other.dz, -height, height);
        is_hit.then_some([low, high])
    }
}

/// Полоса вокруг отрезка: запас за концами, полуширина, сдвиг вбок, допуск по высоте.
#[derive(Clone, Copy)]
struct Band {
    pad: f64,
    half_width: f64,
    side: f64,
    height: f64,
}

const fn band(pad: f64, half_width: f64) -> Band {
    Band { pad, half_width, side: 0.0, height: 0.8 }
}

/// Что лежит в клетке и мешает краске.
#[derive(Clone, Copy)]
enum Owner<'a> {
    Rail,
    /// Настил моста со своей разметкой, полуширина.
    Deck(f64),
    /// Ось дороги, полуширина.
    Arm(&'a Road, f64),
    /// Уже положенная краска.
    Paint(&'a Road, StripRole),
}

impl<'a> Owner<'a> {
    fn road(&self) -> Option<&'a Road> {
        match *self {
            Self::Rail | Self::Deck(_) => None,
            Self::Arm(road, _) | Self::Paint(road, _) => Some(road),
        }
    }
}

struct Obstacle<'a> {
    segment: Segment,
    owner: Owner<'a>,
    /// Какая полоса проверяла его последней.
    seen_by: Option<usize>,
}

/// Сдвиг края к соседней полосе: направление и величина.
#[derive(Clone, Copy, Default)]
struct EdgeFit {
    nx: f64,
    ny: f64,
    shift: f64,
}

struct PaintStrip<'a> {
    segment: Segment,
    stripe: Stripe,
    road: &'a Road,
    priority: u8,
}

/// Край дороги в очереди: какая это полоса и какие у её концов сдвиги. Соседние куски делят один сдвиг.
struct EdgeStrip {
    strip: usize,
    start: usize,
    end: usize,
}

/// Готовит мост со своей моделью: краска поверх него не рисуется. Профиль высот берётся у дороги `source`.
pub(super) fn deck_masks(deck: BridgeDeck, source: &Road) -> Vec<Segment> {
    let BridgeDeck { start: a, end: b, runout, .. } = deck;
    let Some(axis) = Segment::new([a[0], a[1], 0.0], [b[0], b[1], 0.0]) else { return vec![] };
    let heights = source.heights.as_deref().unwrap_or_default();
    let station = |(i, &height): (usize, &f32)| {
        let point = source.point(i);
        ((point[0] - a[0]) * axis.dx + (point[1] - a[1]) * axis.dy, f64::from(height))
    };
    let mut profile: Vec<(f64, f64)> = heights.iter().enumerate().map(station).collect();
    profile.sort_by(|p, q| p.0.total_cmp(&q.0));
    let (Some(&first), Some(&last)) = (profile.first(), profile.last()) else { return vec![] };
    profile.insert(0, (-runout, first.1));
    profile.push((axis.length + runout, last.1));
    let point = |(along, height): (f64, f64)| [a[0] + along * axis.dx, a[1] + along * axis.dy, height];
    profile.windows(2).filter_map(|pair| Segment::new(point(pair[0]), point(pair[1]))).collect()
}

/// Отмечает дороги, вдоль которых идут рельсы: шейдер не умеет обрезать отдельный штрих, их полосы рисует отдельный проход.
/// `tiles`: номера дорог и рельсы каждой плитки. Вызывается один раз, чтобы соседние плитки рисовали дорогу одинаково.
pub fn mark_roads_with_tracks<'a, Line: AsRef<[f32]> + 'a>(roads: &mut [Road], tiles: impl IntoIterator<Item = (&'a [usize], &'a [Line])>) {
    for (indices, lines) in tiles {
        let segments = |points: &[f32]| -> Vec<Segment> {
            let point = |i: usize| [f64::from(points[2 * i]), f64::from(points[2 * i + 1]), 0.0];
            (1..points.len() / 2).filter_map(|i| Segment::new(point(i - 1), point(i))).collect()
        };
        let rails: Vec<Segment> = lines.iter().flat_map(|line| segments(line.as_ref())).collect();
        for &index in indices {
            let road = &mut roads[index];
            let is_unmarked = road.rules.as_ref().and_then(|rules| rules.lines.as_ref()).is_some_and(|lines| lines.is_unmarked);
            if road.clips_dashes || road.class > 4 || road.width < 4.5 || is_unmarked {
                continue;
            }
            if road.lane_count == 1 || (road.lane_count == 0 && (road.class > 3 || road.width < 6.5)) {
                continue;
            }
            let width = road.width;
            let is_on_rails =
                |segment: &Segment| rails.iter().any(|rail| segment.overlap(rail, band(width / 2.0, width / 2.0 + 2.0)).is_some());
            if segments(&road.points).iter().any(is_on_rails) {
                road.clips_dashes = true;
                if let Some(rules) = &mut road.rules {
                    rules.lines.get_or_insert_default();
                }
            }
        }
    }
}

/// Разметка одной плитки: сначала собирается вся, потом режется по старшинству.
pub(super) struct StripBatch<'a> {
    obstacles: Vec<Obstacle<'a>>,
    cells: HashMap<[i32; 2], Vec<usize>>,
    queue: Vec<PaintStrip<'a>>,
    edges: Vec<EdgeStrip>,
    fits: Vec<EdgeFit>,
}

fn cells_around(from: [f64; 2], to: [f64; 2], pad: f64) -> impl Iterator<Item = [i32; 2]> {
    let cell = |v: f64| (v / CELL).floor() as i32;
    let range = |axis: usize| cell(min(from[axis], to[axis]) - pad)..=cell(max(from[axis], to[axis]) + pad);
    let rows = range(1);
    range(0).flat_map(move |x| rows.clone().map(move |y| [x, y]))
}

fn direction_of(road: &Road) -> f64 {
    f64::from(road.rules.as_ref().and_then(|rules| rules.direction).unwrap_or(0))
}

fn center_of(road: &Road) -> Option<CenterLine> {
    road.rules.as_ref()?.lines.as_ref()?.center
}

impl<'a> StripBatch<'a> {
    /// `tracks`: трамвайные пути, `decks`: настилы мостов по номеру дороги.
    pub fn new(tracks: &[Vec<[f64; 3]>], roads: &[&'a Road], decks: &HashMap<usize, (f64, Vec<Segment>)>) -> Self {
        let mut batch = Self { obstacles: vec![], cells: HashMap::new(), queue: vec![], edges: vec![], fits: vec![] };
        for rail in tracks.iter().flat_map(|track| track.windows(2)).filter_map(|pair| Segment::new(pair[0], pair[1])) {
            batch.insert(rail, Owner::Rail, 0.0);
        }
        // на косых перекрёстках круглого отступа от узла мало, нужна настоящая ширина примыкающей дороги
        for &road in roads {
            if let Some((half_width, masks)) = decks.get(&road.index) {
                for &mask in masks {
                    batch.insert(mask, Owner::Deck(*half_width), *half_width);
                }
            }
            if road.class > 4 || road.width < 4.0 {
                continue;
            }
            let half = road.width / 2.0;
            let point = |i: usize| [road.point(i)[0], road.point(i)[1], road.height(i)];
            for i in 1..road.point_count() {
                if let Some(arm) = Segment::new(point(i - 1), point(i)) {
                    batch.insert(arm, Owner::Arm(road, half), half);
                }
            }
        }
        batch
    }

    fn insert(&mut self, segment: Segment, owner: Owner<'a>, pad: f64) {
        for cell in cells_around([segment.x, segment.y], [segment.end_x, segment.end_y], pad) {
            self.cells.entry(cell).or_default().push(self.obstacles.len());
        }
        self.obstacles.push(Obstacle { segment, owner, seen_by: None });
    }

    /// Насколько сдвинуть конец края к краю встречной дороги: слишком узкая полоска между ними на асфальте не видна.
    /// У мостов, трамваев и широких островков края остаются на месте.
    fn fit_edge(&self, a: [f64; 3], b: [f64; 3], road: &Road) -> EdgeFit {
        let (x, y) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        let direction = direction_of(road);
        let width = hypot(&[b[0] - a[0], b[1] - a[1]]);
        if width == 0.0 {
            return EdgeFit::default();
        }
        let (nx, ny) = ((b[0] - a[0]) * direction / width, (b[1] - a[1]) * direction / width);
        let mut peer: Option<&Road> = None;
        let (mut spacing, mut is_skipped) = (f64::INFINITY, false);
        let near = cells_around([x, y], [x, y], 9.0).filter_map(|cell| self.cells.get(&cell)).flatten();
        for &id in near {
            let Obstacle { segment, owner, .. } = &self.obstacles[id];
            let (dx, dy) = (x - segment.x, y - segment.y);
            let along = dx * segment.dx + dy * segment.dy;
            if along < -0.1 || along > segment.length + 0.1 {
                continue;
            }
            let lateral = dy * segment.dx - dx * segment.dy;
            let (other, arm) = match *owner {
                Owner::Rail => {
                    is_skipped |= lateral.abs() < 9.0;
                    continue;
                }
                Owner::Arm(other, arm) if !std::ptr::eq(other, road) => (other, arm),
                _ => continue,
            };
            let has_inner_edge = other.rules.as_ref().and_then(|rules| rules.lines.as_ref()).is_some_and(|lines| lines.has_inner_edge);
            if other.name_index != road.name_index || other.heights.is_some() || other.is_bridge || !has_inner_edge {
                continue;
            }
            let sign = direction_of(other);
            if (ny * segment.dx - nx * segment.dy) * sign > -0.996 {
                continue;
            }
            let gap = lateral * sign - arm + 0.2;
            if !(0.28..=2.85).contains(&gap) {
                continue;
            }
            is_skipped |= peer.is_some_and(|peer| !std::ptr::eq(peer, other));
            peer = Some(other);
            spacing = min(spacing, gap);
        }
        let shift = if is_skipped || peer.is_none() { 0.0 } else { max(0.0, (spacing - 0.36) / 2.0) };
        EdgeFit { nx, ny, shift }
    }

    pub fn add(&mut self, stripe: Stripe, road: &'a Road) {
        let [a, b, c, d] = stripe.quad;
        let middle = |p: [f64; 3], q: [f64; 3]| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, p[2]];
        let segment = match stripe.axis {
            Some([from, to]) => Segment::new(from, to),
            None => Segment::new(middle(a, d), middle(b, c)),
        };
        let Some(segment) = segment else { return };
        if stripe.role == StripRole::Edge && road.name_index != 0 && road.heights.is_none() && !road.is_bridge {
            let is_joined = |edge: &&EdgeStrip| {
                let previous = &self.queue[edge.strip];
                let (end_x, end_y) = (previous.segment.end_x, previous.segment.end_y);
                std::ptr::eq(previous.road, road) && hypot(&[segment.x - end_x, segment.y - end_y]) < 0.001
            };
            let joined = self.edges.last().filter(is_joined).map(|edge| edge.end);
            let start = joined.unwrap_or_else(|| {
                self.fits.push(self.fit_edge(a, d, road));
                self.fits.len() - 1
            });
            let mut end = self.fit_edge(b, c, road);
            end.shift = min(end.shift, self.fits[start].shift + 0.065 * segment.length);
            self.fits.push(end);
            self.edges.push(EdgeStrip { strip: self.queue.len(), start, end: self.fits.len() - 1 });
        }
        let priority = match stripe.role {
            _ if stripe.is_dashed => 0,
            StripRole::Change => 6,
            _ if center_of(road) == Some(CenterLine::NoPassing) => 5,
            _ if stripe.axis.is_some() => 4,
            StripRole::Edge => 3,
            StripRole::Center | StripRole::SharedSingle => 2,
            _ => 1,
        };
        self.queue.push(PaintStrip { segment, stripe, road, priority });
    }

    /// Какой кусок полосы отрезает чужая дорога. Продолжение прямой дороги и прямые запреты перестроения остаются.
    fn cut_by_arm(strip: &PaintStrip, arm_segment: &Segment, other: &Road, arm: f64) -> Option<[f64; 2]> {
        let PaintStrip { segment, stripe, road, .. } = strip;
        let dot = segment.dot(arm_segment).abs();
        let is_double = stripe.axis.is_some();
        let low = |pad, half_width| Band { height: 0.35, ..band(pad, half_width) };
        if dot < 0.82 {
            return segment.overlap(arm_segment, low(0.15, arm + 0.18));
        }
        if stripe.role == StripRole::Change || matches!(center_of(road), Some(CenterLine::Contraflow | CenterLine::NoPassing)) {
            return None;
        }
        if dot < 0.99 {
            return segment.overlap(arm_segment, low(0.15, arm + if is_double { 0.22 } else { 0.08 }));
        }
        if is_double || stripe.role == StripRole::SharedSingle {
            return None;
        }
        let rules = other.rules.as_ref()?;
        let count = rules.lanes?.total();
        if count == 0 || (other.lane_count != 0 && other.lane_count != count) {
            return None;
        }
        let inset = rules.lines.as_ref().and_then(|lines| lines.inset).unwrap_or(0.0);
        let pitch = (2.0 * arm - inset) / f64::from(count);
        if pitch < 2.35 {
            return None;
        }
        // край дороги и граница между полосами краске не мешают, мешает середина чужой полосы
        let sign = if rules.direction == Some(-1) { -1.0 } else { 1.0 };
        (0..count).find_map(|k| {
            let side = sign * ((f64::from(k) + 0.5) * pitch - arm);
            segment.overlap(arm_segment, Band { side, ..low(0.1, 0.98) })
        })
    }

    fn clip(&mut self, index: usize, paint: &mut dyn FnMut(Mark)) {
        let strip = &self.queue[index];
        let (segment, role, road) = (strip.segment, strip.stripe.role, strip.road);
        let is_double = strip.stripe.axis.is_some();
        let (mut cuts, mut left, mut right) = (vec![], vec![], vec![]);
        for cell in cells_around([segment.x, segment.y], [segment.end_x, segment.end_y], 4.0) {
            let Some(ids) = self.cells.get(&cell) else { continue };
            for &id in ids {
                let Obstacle { segment: other, owner, seen_by } = &mut self.obstacles[id];
                if *seen_by == Some(index) || owner.road().is_some_and(|other| std::ptr::eq(other, road)) {
                    continue;
                }
                *seen_by = Some(index);
                let dot = segment.dot(other);
                let cut = match *owner {
                    Owner::Deck(half_width) => {
                        let margin = if is_double { 0.3 } else { 0.15 };
                        segment.overlap(other, band(margin, half_width + margin))
                    }
                    Owner::Arm(arm_road, arm) => Self::cut_by_arm(strip, other, arm_road, arm),
                    Owner::Rail => {
                        // город отводит пути 3,7 метра, рельсы в 76 сантиметрах от оси
                        if dot.abs() > 0.96 && role != StripRole::Change {
                            let half = |side| segment.overlap(other, Band { side, ..band(0.0, 1.6) });
                            left.extend(half(1.6 * js::sign(dot)));
                            right.extend(half(-1.6 * js::sign(dot)));
                        }
                        segment.overlap(other, band(0.3, if is_double { 2.3 } else { 2.07 }))
                    }
                    Owner::Paint(other_road, other_role) if dot.abs() > 0.96 => {
                        let directions = direction_of(road) * direction_of(other_road);
                        if role == StripRole::Edge && other_role == StripRole::Edge && dot * directions < 0.0 {
                            // края встречных дорог могут стоять парой, если между ними больше 28 сантиметров
                            let sign = direction_of(road) * js::sign(dot);
                            segment.overlap(other, Band { side: 0.46 * sign, ..band(0.0, 0.74) })
                        } else {
                            segment.overlap(other, band(0.0, 1.2))
                        }
                    }
                    Owner::Paint(..) => None,
                };
                cuts.extend(cut);
            }
        }
        // полоска между двумя путями тоже остаётся чистой
        for &[a, b] in &left {
            for &[c, d] in &right {
                let (low, high) = (max(a, c), min(b, d));
                if high > low {
                    cuts.push([low, high]);
                }
            }
        }

        let (quad, is_dashed) = (strip.stripe.quad, strip.stripe.is_dashed);
        let kind = if is_dashed { MarkKind::Dash(role) } else { MarkKind::Solid(role) };
        if cuts.is_empty() {
            paint(Mark { points: &quad, road, kind });
            self.insert(segment, Owner::Paint(road, role), 0.0);
            return;
        }
        let shortest = if role == StripRole::Change {
            0.08
        } else if is_dashed {
            0.75
        } else {
            0.4
        };
        let mut emit = |low: f64, high: f64| {
            if high - low < shortest {
                return;
            }
            let at = |a: usize, b: usize, u: f64| -> [f64; 3] {
                std::array::from_fn(|i| quad[a][i] + (quad[b][i] - quad[a][i]) * u / segment.length)
            };
            paint(Mark { points: &[at(0, 1, low), at(0, 1, high), at(3, 2, high), at(3, 2, low)], road, kind });
            let point = |u: f64| [segment.x + u * segment.dx, segment.y + u * segment.dy, segment.height + u * segment.dz];
            let part = Segment::new(point(low), point(high)).unwrap_or(segment);
            self.insert(part, Owner::Paint(road, role), 0.0);
        };
        cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut start = 0.0;
        for [low, high] in cuts {
            if low > start {
                emit(start, low);
            }
            start = max(start, high);
        }
        emit(start, segment.length);
    }

    /// Режет всё собранное и отдаёт готовые полосы.
    pub fn flush(mut self, paint: &mut dyn FnMut(Mark)) {
        // сужение ограничено в обе стороны, на изгибе конец общий
        for edge in self.edges.iter().rev() {
            let PaintStrip { segment, stripe, .. } = &mut self.queue[edge.strip];
            let end = self.fits[edge.end];
            let start = &mut self.fits[edge.start];
            start.shift = min(start.shift, end.shift + 0.065 * segment.length);
            let start = *start;
            if start.shift == 0.0 && end.shift == 0.0 {
                continue;
            }
            for (corner, fit) in stripe.quad.iter_mut().zip([start, end, end, start]) {
                corner[0] += fit.nx * fit.shift;
                corner[1] += fit.ny * fit.shift;
            }
            let moved = Segment::new(
                [segment.x + start.nx * start.shift, segment.y + start.ny * start.shift, segment.height],
                [segment.end_x + end.nx * end.shift, segment.end_y + end.ny * end.shift, segment.height + segment.dz * segment.length],
            );
            *segment = moved.unwrap_or(*segment);
        }
        self.queue.sort_by_key(|strip| (std::cmp::Reverse(strip.priority), strip.road.index));
        for index in 0..self.queue.len() {
            self.clip(index, paint);
        }
    }
}
