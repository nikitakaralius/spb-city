//! Путь машины: полоса дороги или поворот на перекрёстке, размеченные по длине.

use shared::city::Road;
use shared::js::{atan2, clamp, max, min, sin};
use shared::math::{length2, lerp, wrap_angle};

use super::graph::{ArcId, ClusterId, Edge};

/// Номер пути. Пути не удаляются, номера идут подряд с нуля.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PathId(pub(super) u32);

impl PathId {
    pub(in crate::traffic) fn index(self) -> usize {
        self.0 as usize
    }
}

/// Точка на пути: место, высота, единичное направление езды.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathPoint {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub dx: f64,
    pub dy: f64,
}

/// Стоп-линия: расстояние от начала пути и сдвиг цикла светофора.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopLine {
    pub at: f64,
    pub phase: f64,
}

/// Поворот через перекрёсток.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Connector {
    pub from: PathId,
    /// Угол поворота, влево больше нуля.
    pub turn: f64,
    pub turn_radius: f64,
}

/// На изгибе ехать не быстрее.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedLimit {
    pub at: f64,
    pub speed: f64,
}

#[derive(Clone, Debug)]
pub struct CarPath {
    /// Точки: x, y, высота, расстояние от начала.
    pub points: Vec<[f64; 4]>,
    pub length: f64,
    pub speed_limits: Vec<SpeedLimit>,
    /// Отсчёты через 1,3 метра.
    pub samples: Vec<PathPoint>,
    pub stop_lines: Vec<StopLine>,
    pub bus_stops: Vec<f64>,
    /// Направление дороги, у поворота то, куда он ведёт.
    pub arc: ArcId,
    /// Номер дороги.
    pub road: usize,
    /// Номер от правого края, -1: середина проезжей части.
    pub lane: i32,
    /// Перекрёсток, на котором путь лежит.
    pub cluster: Option<ClusterId>,
    pub connector: Option<Connector>,
}

pub(super) type LinePoint = [f64; 3];

/// Чей это путь.
pub(super) struct PathOwner {
    pub arc: ArcId,
    pub road: usize,
    pub lane: i32,
    pub cluster: Option<ClusterId>,
}

/// Излом ломаной в средней из трёх точек, без знака.
fn bend_at(previous: [f64; 2], corner: [f64; 2], following: [f64; 2]) -> f64 {
    wrap_angle(atan2(following[0] - corner[0], following[1] - corner[1]) - atan2(corner[0] - previous[0], corner[1] - previous[1])).abs()
}

fn flat<const N: usize>(point: &[f64; N]) -> [f64; 2] {
    [point[0], point[1]]
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    length2(b[0] - a[0], b[1] - a[1])
}

fn or_one(length: f64) -> f64 {
    if length == 0.0 { 1.0 } else { length }
}

impl CarPath {
    pub(super) fn new(line: &[LinePoint], owner: PathOwner, connector: Option<Connector>) -> Self {
        let mut along = 0.0;
        let mut points: Vec<[f64; 4]> = Vec::with_capacity(line.len());
        for (i, point) in line.iter().enumerate() {
            if i > 0 {
                along += distance(flat(&line[i - 1]), flat(point));
            }
            points.push([point[0], point[1], point[2], along]);
        }
        let PathOwner { arc, road, lane, cluster } = owner;
        let mut path = Self {
            points,
            length: max(along, 0.01),
            speed_limits: vec![],
            samples: vec![],
            stop_lines: vec![],
            bus_stops: vec![],
            arc,
            road,
            lane,
            cluster,
            connector,
        };
        path.speed_limits = if connector.is_some() { path.connector_speed_limits() } else { path.lane_speed_limits() };
        let count = max(1.0, (path.length / 1.3).ceil());
        path.samples = (0..=count as u32).map(|i| path.at((path.length * f64::from(i)) / count)).collect();
        path
    }

    pub fn is_connector(&self) -> bool {
        self.connector.is_some()
    }

    /// Угол поворота, у полосы ноль.
    pub fn turn(&self) -> f64 {
        self.connector.map_or(0.0, |connector| connector.turn)
    }

    /// Точка в `along` метрах от начала. За краями путь продолжается прямо.
    pub fn at(&self, along: f64) -> PathPoint {
        let (mut low, mut high) = (0, self.points.len() - 1);
        while high - low > 1 {
            let middle = (low + high) >> 1;
            if self.points[middle][3] <= along {
                low = middle;
            } else {
                high = middle;
            }
        }
        let (start, end) = (self.points[low], self.points[high]);
        let t = (along - start[3]) / or_one(end[3] - start[3]);
        let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
        let length = or_one(length2(dx, dy));
        PathPoint {
            x: start[0] + dx * t,
            y: start[1] + dy * t,
            height: start[2] + (end[2] - start[2]) * clamp(t, 0.0, 1.0),
            dx: dx / length,
            dy: dy / length,
        }
    }

    pub fn end(&self) -> PathPoint {
        self.at(self.length)
    }

    /// Расстояние отсчёта от начала.
    pub(in crate::traffic) fn sample_distance(&self, index: usize) -> f64 {
        (self.length * index as f64) / (self.samples.len() - 1) as f64
    }

    /// Изгиб в точке и длина двух отрезков вокруг неё.
    fn bends(&self) -> impl Iterator<Item = (f64, f64, f64)> + '_ {
        self.points
            .windows(3)
            .map(|three| (three[1][3], bend_at(flat(&three[0]), flat(&three[1]), flat(&three[2])), three[2][3] - three[0][3]))
    }

    fn lane_speed_limits(&self) -> Vec<SpeedLimit> {
        self.bends()
            .filter_map(|(at, bend, span)| {
                let half_span = max(0.4, span / 2.0);
                (bend > 0.02 && half_span / bend < 110.0).then(|| SpeedLimit { at, speed: max(2.2, ((2.3 * half_span) / bend).sqrt()) })
            })
            .collect()
    }

    /// На повороте остаются только те ограничения, которых не перекрывают более строгие соседи.
    fn connector_speed_limits(&self) -> Vec<SpeedLimit> {
        let mut limits: Vec<SpeedLimit> = self
            .bends()
            .map(|(at, bend, span)| SpeedLimit { at, speed: clamp(((2.3 * span) / 2.0 / max(0.001, bend)).sqrt(), 2.0, 16.0) })
            .filter(|limit| limit.speed < 14.0)
            .collect();
        limits.sort_by(|first, second| first.speed.total_cmp(&second.speed));
        let mut kept: Vec<SpeedLimit> = vec![];
        for limit in limits {
            let is_covered =
                |other: &SpeedLimit| limit.speed * limit.speed > other.speed * other.speed + 2.4 * (limit.at - other.at).abs() - 1.0;
            if !kept.iter().any(is_covered) {
                kept.push(limit);
            }
        }
        kept
    }
}

/// Линия вдоль участка дороги, сдвинутая от оси вбок.
pub(super) fn offset_edge_line(road: &Road, edge: &Edge, [start, end]: [f64; 2], offset: f64) -> Vec<LinePoint> {
    let mut distances = vec![0.0];
    for i in edge.first + 1..=edge.last {
        distances.push(distances[distances.len() - 1] + distance(road.point(i - 1), road.point(i)));
    }
    let point_at = |along: f64| {
        let mut i = 1;
        while i < distances.len() - 1 && distances[i] < along {
            i += 1;
        }
        let t = (along - distances[i - 1]) / or_one(distances[i] - distances[i - 1]);
        let index = edge.first + i - 1;
        let (a, b) = (road.point(index), road.point(index + 1));
        let height = if road.heights.is_some() { lerp(road.height(index), road.height(index + 1), t) } else { 0.0 };
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, height]
    };
    let inner = &distances[1..distances.len() - 1];
    let mut line = vec![point_at(start)];
    line.extend(inner.iter().filter(|&&along| along > start + 0.6 && along < end - 0.6).map(|&along| point_at(along)));
    line.push(point_at(end));
    let normals: Vec<[f64; 2]> = line
        .windows(2)
        .map(|pair| {
            let (dx, dy) = (pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]);
            let span = or_one(length2(dx, dy));
            [-dy / span, dx / span]
        })
        .collect();
    let shift = |(i, point): (usize, &LinePoint)| {
        let (before, after) = (normals[i.saturating_sub(1)], normals[i.min(line.len() - 2)]);
        let (nx, ny) = (before[0] + after[0], before[1] + after[1]);
        let length = or_one(length2(nx, ny));
        let (nx, ny) = (nx / length, ny / length);
        let miter = min(1.6, 1.0 / max(0.3, nx * before[0] + ny * before[1]));
        [point[0] + nx * offset * miter, point[1] + ny * offset * miter, point[2]]
    };
    line.iter().enumerate().map(shift).collect()
}

/// Скругляет изломы, чтобы машина поворачивала плавно.
pub(super) fn round_corners(line: &[LinePoint]) -> Vec<LinePoint> {
    let mut rounded = vec![line[0]];
    for three in line.windows(3) {
        let [previous, corner, following] = [three[0], three[1], three[2]];
        let length_in = distance(flat(&previous), flat(&corner));
        let length_out = distance(flat(&corner), flat(&following));
        let bend = bend_at(flat(&previous), flat(&corner), flat(&following));
        if bend < 0.03 || length_in < 0.5 || length_out < 0.5 {
            rounded.push(corner);
            continue;
        }
        let cut = min(min(3.0 + bend * 9.0, 2.0 / max(0.05, sin(bend / 2.0))), min(length_in * 0.48, length_out * 0.48));
        let steps = min(8.0, 2.0 + (bend * 7.0).ceil()) as u32;
        let towards = |to: LinePoint, length: f64| -> LinePoint {
            std::array::from_fn(|axis| corner[axis] + ((to[axis] - corner[axis]) * cut) / length)
        };
        let (start, end) = (towards(previous, length_in), towards(following, length_out));
        for i in 0..=steps {
            let t = f64::from(i) / f64::from(steps);
            let rest = 1.0 - t;
            rounded.push(std::array::from_fn(|axis| start[axis] * rest * rest + 2.0 * corner[axis] * rest * t + end[axis] * t * t));
        }
    }
    rounded.push(line[line.len() - 1]);
    rounded
}

fn bezier_line(start: PathPoint, end: PathPoint, [start_handle, end_handle]: [f64; 2]) -> Vec<LinePoint> {
    let chord = length2(end.x - start.x, end.y - start.y);
    let steps = max(3.0, ((chord + start_handle + end_handle) * 0.8).ceil());
    (0..=steps as u32)
        .map(|i| {
            let t = f64::from(i) / steps;
            let rest = 1.0 - t;
            let (b0, b1, b2, b3) = (rest * rest * rest, 3.0 * rest * rest * t, 3.0 * rest * t * t, t * t * t);
            let mix = |from: f64, from_slope: f64, to: f64, to_slope: f64| {
                from * b0 + (from + from_slope * start_handle) * b1 + (to - to_slope * end_handle) * b2 + to * b3
            };
            [mix(start.x, start.dx, end.x, end.dx), mix(start.y, start.dy, end.y, end.dy), start.height + (end.height - start.height) * t]
        })
        .collect()
}

/// Самый крутой изгиб линии, метры радиуса.
fn min_turn_radius(line: &[LinePoint]) -> f64 {
    line.windows(3).fold(1000.0, |radius, three| {
        let [a, b, c] = [flat(&three[0]), flat(&three[1]), flat(&three[2])];
        let bend = bend_at(a, b, c);
        if bend > 0.001 { min(radius, (distance(a, b) + distance(b, c)) / 2.0 / bend) } else { radius }
    })
}

/// Дуга поворота с её радиусом: если выходит слишком круто, пробует более длинные рычаги.
pub(super) fn fit_turn_line(start: PathPoint, end: PathPoint, cross: f64, dot: f64) -> (Vec<LinePoint>, f64) {
    const TIGHT_RADIUS: f64 = 5.0;
    const HANDLES: [f64; 4] = [0.36, 0.5, 0.7, 0.95];
    let (dx, dy) = (end.x - start.x, end.y - start.y);
    let chord = length2(dx, dy);
    let handles = if dot < -0.93 {
        [max(4.0, chord) * 1.25; 2]
    } else if cross.abs() > 0.2 {
        let start_reach = (dx * end.dy - dy * end.dx) / cross;
        let end_reach = (dx * start.dy - dy * start.dx) / cross;
        if start_reach > 0.5 && end_reach > 0.5 { [min(start_reach * 0.6, chord), min(end_reach * 0.6, chord)] } else { [chord * 0.45; 2] }
    } else {
        [chord * 0.36; 2]
    };
    let mut line = bezier_line(start, end, handles);
    let mut best_radius = min_turn_radius(&line);
    if best_radius < TIGHT_RADIUS {
        for from in HANDLES {
            for to in HANDLES {
                let candidate = bezier_line(start, end, [chord * from, chord * to]);
                let radius = min_turn_radius(&candidate);
                if radius > best_radius * 1.05 {
                    (best_radius, line) = (radius, candidate);
                }
            }
        }
    }
    (line, best_radius)
}
