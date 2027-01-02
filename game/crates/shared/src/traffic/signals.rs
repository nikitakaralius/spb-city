//! Светофоры: какие стоят на одном перекрёстке, где у дорог стоп-линии и куда поставить столбы.

use std::collections::HashMap;

use indexmap::IndexMap;

use crate::city::{City, Road, hash01};
use crate::driving::controls::signal_faces;
use crate::js::{clamp, max, min};
use crate::math::length2;

const CELL: f64 = 16.0;
const WIDE_CELL: f64 = 32.0;

/// Стоп-линия на дороге.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadStop {
    /// Отрезок дороги и место светофора на нём.
    pub segment: usize,
    pub along: f64,
    /// Для кого она: по порядку точек и против.
    pub stops_forward: bool,
    pub stops_backward: bool,
    /// За сколько метров до светофора вставать.
    pub forward_distance: f64,
    pub backward_distance: f64,
    /// Сдвиг цикла, от 0 до 1.
    pub phase: f64,
}

/// Столб светофора: место на стоп-линии, высота, направление езды, отступ вправо, сдвиг цикла.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignalPost {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub direction: [f64; 2],
    pub side: f64,
    pub phase: f64,
}

#[derive(Clone, Debug, Default)]
pub struct TrafficSignals {
    /// Стоп-линии по номеру дороги.
    pub stops: HashMap<usize, Vec<RoadStop>>,
    pub posts: Vec<SignalPost>,
}

/// Дорога у светофора.
struct Approach<'a> {
    road: &'a Road,
    segment: usize,
    along: f64,
    direction: [f64; 2],
    distance: f64,
    /// Длина первого найденного отрезка, при уточнении места не меняется.
    segment_length: f64,
}

struct Signal<'a> {
    at: [f64; 2],
    approaches: Vec<Approach<'a>>,
    /// Номер другого светофора того же перекрёстка.
    parent: usize,
    is_crossroad: bool,
}

type Grid<T> = HashMap<[i32; 2], Vec<T>>;

fn cell_of(point: [f64; 2], size: f64) -> [i32; 2] {
    point.map(|v| (v / size).floor() as i32)
}

fn around<T>(grid: &Grid<T>, [x, y]: [i32; 2]) -> impl Iterator<Item = &T> {
    (-1..2).flat_map(move |dx| (-1..2).map(move |dy| [x + dx, y + dy])).filter_map(|cell| grid.get(&cell)).flatten()
}

fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// Номер главного светофора перекрёстка, путь к нему по дороге укорачивается.
fn find_root(signals: &mut [Signal], mut index: usize) -> usize {
    while signals[index].parent != index {
        signals[index].parent = signals[signals[index].parent].parent;
        index = signals[index].parent;
    }
    index
}

fn attach_roads<'a>(signals: &mut [Signal<'a>], roads: &'a [Road]) {
    let mut grid: Grid<usize> = HashMap::new();
    for (index, signal) in signals.iter().enumerate() {
        grid.entry(cell_of(signal.at, CELL)).or_default().push(index);
    }
    for road in roads.iter().filter(|road| road.class <= 4) {
        for segment in 0..road.point_count() - 1 {
            let (start, end) = (road.point(segment), road.point(segment + 1));
            let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
            let segment_length = length2(dx, dy);
            if segment_length < 0.01 {
                continue;
            }
            let low = cell_of([min(start[0], end[0]) - 1.0, min(start[1], end[1]) - 1.0], CELL);
            let high = cell_of([max(start[0], end[0]) + 1.0, max(start[1], end[1]) + 1.0], CELL);
            let cells = (low[0]..=high[0]).flat_map(|x| (low[1]..=high[1]).map(move |y| [x, y]));
            for &index in cells.filter_map(|cell| grid.get(&cell)).flatten() {
                let signal = &mut signals[index];
                let along =
                    min(segment_length, max(0.0, ((signal.at[0] - start[0]) * dx + (signal.at[1] - start[1]) * dy) / segment_length));
                let direction = [dx / segment_length, dy / segment_length];
                let distance = length2(start[0] + direction[0] * along - signal.at[0], start[1] + direction[1] * along - signal.at[1]);
                if distance > 1.1 {
                    continue;
                }
                match signal.approaches.iter_mut().find(|approach| std::ptr::eq(approach.road, road)) {
                    Some(known) if distance < known.distance => {
                        *known = Approach { road, segment, along, direction, distance, segment_length: known.segment_length };
                    }
                    Some(_) => {}
                    None => signal.approaches.push(Approach { road, segment, along, direction, distance, segment_length }),
                }
            }
        }
    }
}

/// Светофоры ближе 32 метров работают вместе. Номера светофоров по перекрёсткам.
fn group_signals(signals: &mut [Signal]) -> Vec<Vec<usize>> {
    let mut grid: Grid<usize> = HashMap::new();
    let used: Vec<usize> = (0..signals.len()).filter(|&index| !signals[index].approaches.is_empty()).collect();
    for &index in &used {
        let [x, y] = signals[index].at;
        let cell = cell_of([x, y], WIDE_CELL);
        for &other in around(&grid, cell) {
            let [other_x, other_y] = signals[other].at;
            if length2(other_x - x, other_y - y) < 32.0 {
                let root = find_root(signals, other);
                let own = find_root(signals, index);
                signals[own].parent = root;
            }
        }
        grid.entry(cell).or_default().push(index);
    }
    let mut groups: IndexMap<usize, Vec<usize>> = IndexMap::new();
    for index in used {
        groups.entry(find_root(signals, index)).or_default().push(index);
    }
    groups.into_values().collect()
}

/// Не пускает ли этот светофор уже другой на том же перекрёстке: на выезде и сразу за ним второй не нужен.
fn is_covered(signal: &Signal, cluster: &[&Signal], center: [f64; 2], forward: [f64; 2]) -> bool {
    let to_center = (center[0] - signal.at[0]) * forward[0] + (center[1] - signal.at[1]) * forward[1];
    if !signal.is_crossroad && cluster.len() > 1 && to_center < -3.0 {
        return true;
    }
    cluster.iter().any(|other| {
        let gap = [signal.at[0] - other.at[0], signal.at[1] - other.at[1]];
        let ahead = gap[0] * forward[0] + gap[1] * forward[1];
        let reach = if ahead > 8.0 { clamp(ahead * 0.7, 7.0, 10.0) } else { 7.0 };
        !std::ptr::eq(*other, signal)
            && ahead > 3.0
            && ahead < 34.0
            && cross(gap, forward).abs() < reach
            && (other.is_crossroad || signal.is_crossroad)
    })
}

impl TrafficSignals {
    pub fn new(city: &City) -> Self {
        let mut signals: Vec<Signal> = vec![];
        let mut crossings: Grid<[f64; 2]> = HashMap::new();
        for node in &city.street_nodes {
            let at = [node.x, node.y];
            match node.kind {
                3 => crossings.entry(cell_of(at, WIDE_CELL)).or_default().push(at),
                1 => signals.push(Signal { at, approaches: vec![], parent: signals.len(), is_crossroad: false }),
                _ => {}
            }
        }
        attach_roads(&mut signals, &city.roads);
        let clusters = group_signals(&mut signals);
        for signal in &mut signals {
            let Some(first) = signal.approaches.first().map(|approach| approach.direction) else { continue };
            signal.is_crossroad = signal.approaches.iter().any(|approach| cross(approach.direction, first).abs() > 0.5);
        }
        let mut result = Self::default();
        for cluster in clusters {
            let cluster: Vec<&Signal> = cluster.into_iter().map(|index| &signals[index]).collect();
            result.add_cluster(&cluster, &crossings);
        }
        result
    }

    fn add_cluster(&mut self, cluster: &[&Signal], crossings: &Grid<[f64; 2]>) {
        let count = cluster.len() as f64;
        let center = cluster.iter().fold([0.0, 0.0], |sum, signal| [sum[0] + signal.at[0] / count, sum[1] + signal.at[1] / count]);
        // фазу задаёт самая важная дорога, поперечные получают вторую половину цикла
        let is_more_important = |a: &Road, b: &Road| a.class < b.class || (a.class == b.class && a.width > b.width);
        let main = cluster
            .iter()
            .flat_map(|signal| &signal.approaches)
            .reduce(|main, approach| if is_more_important(approach.road, main.road) { approach } else { main });
        let Some(main) = main else { return };
        let base_phase = hash01(center[0], center[1]);
        for signal in cluster {
            for approach in &signal.approaches {
                let [ux, uy] = approach.direction;
                let is_parallel = (ux * main.direction[0] + uy * main.direction[1]).abs() > 0.707;
                let phase = (base_phase + if is_parallel { 0.0 } else { 0.5 }) % 1.0;
                self.add_approach(signal, approach, cluster, center, phase, crossings);
            }
        }
    }

    fn add_approach(
        &mut self,
        signal: &Signal,
        approach: &Approach,
        cluster: &[&Signal],
        center: [f64; 2],
        phase: f64,
        crossings: &Grid<[f64; 2]>,
    ) {
        let &Approach { road, segment, along, direction: [ux, uy], segment_length, .. } = approach;
        let mut cross_half_width = 1.0;
        if signal.is_crossroad {
            for other in signal.approaches.iter().filter(|other| cross(other.direction, [ux, uy]).abs() > 0.5) {
                cross_half_width = max(cross_half_width, min(13.0, other.road.width / 2.0 + 3.5));
            }
        }
        let is_reversed = road.rules.as_ref().is_some_and(|rules| rules.direction == Some(-1));
        let directions: &[i8] = match (road.is_one_way, is_reversed) {
            (false, _) => &[1, -1],
            (true, false) => &[1],
            (true, true) => &[-1],
        };
        let mut stop =
            RoadStop { segment, along, stops_forward: false, stops_backward: false, forward_distance: 1.0, backward_distance: 1.0, phase };
        for &direction in directions {
            // в самом начале дороги светофор уже позади
            let is_at_start =
                if direction > 0 { segment == 0 && along < 0.7 } else { segment + 2 == road.point_count() && along > segment_length - 0.7 };
            let d = f64::from(direction);
            let forward = [ux * d, uy * d];
            if is_at_start || is_covered(signal, cluster, center, forward) {
                continue;
            }
            let mut distance = cross_half_width;
            for crossing in around(crossings, cell_of(signal.at, WIDE_CELL)) {
                let gap = [signal.at[0] - crossing[0], signal.at[1] - crossing[1]];
                let ahead = gap[0] * forward[0] + gap[1] * forward[1];
                let is_near = ahead > -9.0 && ahead < distance + 13.0 && ahead < 26.0;
                if is_near && cross(gap, forward).abs() < road.width / 2.0 + 3.0 {
                    distance = max(distance, ahead + 4.0);
                }
            }
            if direction > 0 {
                (stop.stops_forward, stop.forward_distance) = (true, distance);
            } else {
                (stop.stops_backward, stop.backward_distance) = (true, distance);
            }
            if road.width >= 5.0 && signal_faces(road, signal.at[0], signal.at[1], direction) {
                self.posts.push(SignalPost {
                    x: signal.at[0] - forward[0] * distance,
                    y: signal.at[1] - forward[1] * distance,
                    height: road.height(segment),
                    direction: forward,
                    side: road.width / 2.0 + 0.55,
                    phase,
                });
            }
        }
        if stop.stops_forward || stop.stops_backward {
            self.stops.entry(road.index).or_default().push(stop);
        }
    }
}
