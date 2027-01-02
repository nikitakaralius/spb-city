use shared::city::{BridgeCeiling, Road, TILE_SIZE};
use shared::driving::controls::crossing_gaps;
use shared::driving::{DividerMode, LaneLayout};
use shared::geometry::Rgb;
use shared::js::{max, min, or, round};
use shared::math::length2;

use super::site::Site;
use crate::geometry::roads::TrackLine;
use crate::tiles::TileMeshBuilder;
use crate::tiles::ground_mask::points_of;

const ROAD: i16 = 5;
const TRAM: i16 = 7;
const RAILWAY: i16 = 13;
/// Выше этого дорога уже на большом мосту, а он гладкий.
const LOW_BRIDGE: f64 = 2.7;

/// Лента вдоль линии: разметка дороги или рельсы.
struct Ribbon<'a> {
    /// Точки и высота.
    path: &'a [[f64; 3]],
    /// Лежит на мосту, высоту надо брать у настила.
    is_raised: bool,
    width: f64,
    material: i16,
    color: Rgb,
    lift: f64,
    /// Сколько не доходить до перекрёстка, 0: идти насквозь.
    trim: f64,
    /// Самая высокая точка моста.
    deck_top: f64,
}

/// Точка на оси ленты.
#[derive(Clone, Copy)]
struct Station {
    at: [f64; 3],
    /// Путь от начала линии.
    run: f64,
    alpha: f64,
}

struct RibbonPainter<'a> {
    mesh: &'a mut TileMeshBuilder,
    site: &'a Site<'a>,
    /// Разрывы у переходов: место и радиус.
    gaps: Vec<[f64; 3]>,
}

/// Разметка дорог, рельсы трамвая и железная дорога.
pub(super) fn add_road_surfaces(mesh: &mut TileMeshBuilder, site: &Site<'_>, tracks: &[TrackLine]) {
    let gaps = crossing_gaps(site.roads.iter().copied());
    let mut painter = RibbonPainter { mesh, site, gaps };
    for road in site.roads.iter().copied().filter(|road| is_marked(site, road)) {
        let path: Vec<[f64; 3]> = (0..road.point_count()).map(|i| [road.point(i)[0], road.point(i)[1], road.height(i)]).collect();
        painter.add(&Ribbon {
            path: &path,
            is_raised: road.heights.is_some(),
            width: road.width,
            material: ROAD,
            color: road_code(site, road),
            lift: if road.heights.is_some() { 0.1 } else { 0.05 },
            trim: road.width * 0.5 + 6.0,
            deck_top: if road.is_bridge { road.peak_height } else { 9.0 },
        });
    }
    for track in tracks {
        painter.add(&Ribbon {
            path: &track.points,
            is_raised: track.is_raised,
            width: 2.5,
            material: TRAM,
            color: [120.0, 116.0, 110.0],
            lift: 0.05,
            trim: 0.0,
            deck_top: track.points.iter().map(|point| point[2]).fold(f64::NEG_INFINITY, max),
        });
    }
    for line in site.plan.rail_in(site.tile) {
        let path: Vec<[f64; 3]> = points_of(line).map(|[x, y]| [x, y, 0.0]).collect();
        painter.add(&Ribbon {
            path: &path,
            is_raised: false,
            width: 3.2,
            material: RAILWAY,
            color: [110.0, 100.0, 92.0],
            lift: 0.2,
            trim: 0.0,
            deck_top: 0.0,
        });
    }
}

fn is_marked(site: &Site<'_>, road: &Road) -> bool {
    let has_lanes = road.rules.as_ref().is_some_and(|rules| rules.lanes.is_some()) && road.lane_count > 1;
    (road.class <= 4 || has_lanes) && road.width >= 4.5 && !site.plan.is_skipped_bridge(road)
}

/// Полосы, признаки и ширина дороги тремя байтами для шейдера.
fn road_code(site: &Site<'_>, road: &Road) -> Rgb {
    const ONE_WAY: f64 = 128.0;
    const LEFT_SHARED: f64 = 64.0;
    const RIGHT_SHARED: f64 = 32.0;
    let layout = LaneLayout::of(road);
    let lane_count = match &layout {
        Some(layout) => f64::from(layout.lane_count),
        None if road.class > 3 || road.width < 6.5 => 1.0,
        None if road.lane_count != 0 => f64::from(road.lane_count),
        None => max(if road.is_one_way { 1.0 } else { 2.0 }, round(road.width / 3.5)),
    };
    let bits = layout.map_or(0, |layout| layout.shader_bits);
    let shared = shared_sides(site, road);
    let when = |is_set: bool, bit: f64| if is_set { bit } else { 0.0 };
    [
        lane_count * 10.0 + f64::from(DividerMode::of(road) as u8),
        f64::from(bits) + when(road.is_one_way && bits & 15 == 0, ONE_WAY) + when(shared[0], LEFT_SHARED) + when(shared[1], RIGHT_SHARED),
        min(255.0, round(road.width * 8.0)),
    ]
}

/// Сливается ли дорога с соседней слева и справа больше чем на половине длины.
fn shared_sides(site: &Site<'_>, road: &Road) -> [bool; 2] {
    let others = || site.roads.iter().filter(|other| !std::ptr::eq(**other, road) && (1..=4).contains(&other.class));
    let is_on_other = |x: f64, y: f64| {
        others().any(|other| {
            (1..other.point_count()).any(|i| {
                let (from, to) = (other.point(i - 1), other.point(i));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let t = (((x - from[0]) * dx + (y - from[1]) * dy) / or(dx * dx + dy * dy, 1.0)).clamp(0.0, 1.0);
                let (ex, ey) = (from[0] + dx * t - x, from[1] + dy * t - y);
                ex * ex + ey * ey < (other.width * other.width) / 4.0
            })
        })
    };
    let (mut total, mut shared) = (0.0, [0.0; 2]);
    let offset = road.width / 2.0 + 0.7;
    for i in 1..road.point_count() {
        let (from, to) = (road.point(i - 1), road.point(i));
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = length2(dx, dy);
        if length < 6.0 {
            continue;
        }
        let middle = [from[0] + dx / 2.0, from[1] + dy / 2.0];
        let (aside_x, aside_y) = ((dy / length) * offset, (dx / length) * offset);
        total += length;
        if is_on_other(middle[0] - aside_x, middle[1] + aside_y) {
            shared[0] += length;
        }
        if is_on_other(middle[0] + aside_x, middle[1] - aside_y) {
            shared[1] += length;
        }
    }
    shared.map(|length| length > total * 0.5)
}

impl RibbonPainter<'_> {
    /// Рисует ленту: рвёт её на переходах и перекрёстках, кладёт на мост.
    fn add(&mut self, ribbon: &Ribbon<'_>) {
        let ceiling = self.site.plan.bridge_ceiling.as_ref().filter(|_| ribbon.is_raised && ribbon.deck_top <= LOW_BRIDGE);
        let step = if ceiling.is_some() { 2.2 } else { 60.0 };
        let is_stop = |[x, y, _]: [f64; 3]| ribbon.trim != 0.0 && self.site.plan.junctions.is_at(x, y);
        let mut strips: Vec<Vec<Station>> = vec![];
        let mut strip: Vec<Station> = vec![];
        let mut travelled = 0.0;
        if let Some(&first) = ribbon.path.first().filter(|&&first| !is_stop(first)) {
            strip.push(Station { at: first, run: 0.0, alpha: 255.0 });
        }
        for (&previous, &point) in ribbon.path.iter().zip(&ribbon.path[1..]) {
            let length = length2(point[0] - previous[0], point[1] - previous[1]);
            let mut from = if is_stop(previous) { min(length, ribbon.trim) } else { 0.0 };
            let end = if is_stop(point) { length - ribbon.trim } else { length };
            if is_stop(previous) {
                strip.clear();
            }
            let station = |distance: f64| Station {
                at: [0, 1, 2].map(|axis| previous[axis] + ((point[axis] - previous[axis]) * distance) / length),
                run: travelled + distance,
                alpha: 255.0,
            };
            let gaps = if ribbon.material == ROAD { self.gaps_on(previous, point, length) } else { vec![] };
            for gap in gaps.iter().map(Some).chain([None]) {
                let to = gap.map_or(end, |[along, pad]| min(end, along - pad));
                if to > from {
                    if strip.is_empty() {
                        strip.push(station(from));
                    }
                    let steps = max(1.0, ((to - from) / step).ceil());
                    strip.extend((1..=steps as u32).map(|k| station(from + ((to - from) * f64::from(k)) / steps)));
                }
                if let Some([along, pad]) = gap {
                    strips.push(std::mem::take(&mut strip));
                    from = max(from, along + pad);
                }
            }
            if is_stop(point) {
                strips.push(std::mem::take(&mut strip));
            }
            travelled += length;
        }
        strips.push(strip);
        for strip in strips {
            self.add_strip(ribbon, strip, ceiling);
        }
    }

    /// Разрывы на отрезке: место вдоль него и запас, по порядку.
    fn gaps_on(&self, [ax, ay, _]: [f64; 3], [bx, by, _]: [f64; 3], length: f64) -> Vec<[f64; 2]> {
        let (dx, dy, divisor) = (bx - ax, by - ay, or(length, 1.0));
        let on_segment = |&[x, y, pad]: &[f64; 3]| {
            let along = ((x - ax) * dx + (y - ay) * dy) / divisor;
            let across = ((x - ax) * dy - (y - ay) * dx).abs() / divisor;
            (along > -pad && along < length + pad && across < 1.2).then_some([along, pad])
        };
        let mut gaps: Vec<[f64; 2]> = self.gaps.iter().filter_map(on_segment).collect();
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        gaps
    }

    fn add_strip(&mut self, ribbon: &Ribbon<'_>, mut strip: Vec<Station>, ceiling: Option<&BridgeCeiling>) {
        /// Развёртка повторяется, иначе на длинной дороге не хватит точности.
        const REPEAT: f64 = 1400.0;
        let [left, bottom] = self.site.origin;
        let center = [left + TILE_SIZE / 2.0, bottom + TILE_SIZE / 2.0];
        let offsets: &[f64] = if ceiling.is_some() && ribbon.width > 4.0 { &[0.5, 0.25, 0.0, -0.25, -0.5] } else { &[0.5, -0.5] };
        if ribbon.material == ROAD && strip.len() > 1 {
            strip = with_faded_ends(&strip);
        }
        let mut previous_row = None;
        for (i, station) in strip.iter().enumerate() {
            let (previous, next) = (&strip[i.saturating_sub(1)], &strip[(i + 1).min(strip.len() - 1)]);
            let (dx, dy) = (next.at[0] - previous.at[0], next.at[1] - previous.at[1]);
            let length = or(length2(dx, dy), 1.0);
            let (nx, ny) = (-dy / length, dx / length);
            let row = self.mesh.vertex_count() as u32;
            for offset in offsets {
                let (x, y) = (station.at[0] + nx * ribbon.width * offset, station.at[1] + ny * ribbon.width * offset);
                let height = ceiling.map_or(station.at[2], |ceiling| ceiling.limit(x, y, station.at[2]));
                self.mesh.add_vertex_with_alpha(
                    [x - left, height + ribbon.lift, -(y - bottom)],
                    ribbon.material,
                    [0.0, 1.0, 0.0],
                    ribbon.color,
                    [station.run % REPEAT, ribbon.width * offset],
                    station.alpha,
                );
            }
            let is_here = (0..2).all(|axis| ((previous.at[axis] + station.at[axis]) / 2.0 - center[axis]).abs() <= TILE_SIZE / 2.0);
            if let Some(before) = previous_row.filter(|_| is_here && station.run % REPEAT > previous.run % REPEAT) {
                for k in 0..offsets.len() as u32 - 1 {
                    self.mesh.add_quad(before + k, before + k + 1, row + k + 1, row + k);
                }
            }
            previous_row = Some(row);
        }
    }
}

/// Добавляет точки у концов полосы и прозрачность разметки: ноль на концах, полная через семь метров.
fn with_faded_ends(strip: &[Station]) -> Vec<Station> {
    let (start, end) = (strip[0].run, strip[strip.len() - 1].run);
    let taper = min(7.0, (end - start) * 0.45);
    let mut stations = vec![strip[0]];
    for pair in strip.windows(2) {
        let (previous, station) = (pair[0], pair[1]);
        for cut in [start + taper, end - taper] {
            if cut > previous.run + 0.05 && cut < station.run - 0.05 {
                let t = (cut - previous.run) / (station.run - previous.run);
                let at = [0, 1, 2].map(|axis| previous.at[axis] + (station.at[axis] - previous.at[axis]) * t);
                stations.push(Station { at, run: cut, alpha: 255.0 });
            }
        }
        stations.push(station);
    }
    for station in &mut stations {
        station.alpha = max(0.0, min(255.0, (255.0 * min(station.run - start, end - station.run)) / taper));
    }
    stations
}
