//! Мост Александра Невского: ось, профиль настила, подъезды и дороги по нему. Внутри моста `u` идёт вдоль него к берегу, `v` поперёк.

use crate::city::Road;
use crate::js;
use crate::math::{clamp01, length2, lerp};

const ORIGIN: [f64; 2] = [4750.5, -1373.75];
pub const AXIS: [f64; 2] = [0.92674, 0.3757];

const RAMP_LENGTH: f64 = 174.0;
const RAMP_EASE: f64 = 50.0;
const RAMP_SLOPE: f64 = 0.03826;

pub const HEIGHT_AT_START: f64 = RAMP_SLOPE * (RAMP_LENGTH - RAMP_EASE / 2.0);
pub const FAR_END_U: f64 = -629.6;
pub const PIER_STEP: f64 = 48.43;
pub const FIRST_PIER_U: f64 = -52.0;
pub const STAIR_STATIONS: [f64; 3] = [14.0, 30.6, 33.8];

pub fn to_local(x: f64, y: f64) -> [f64; 2] {
    let (x, y) = (x - ORIGIN[0], y - ORIGIN[1]);
    [x * AXIS[0] + y * AXIS[1], y * AXIS[0] - x * AXIS[1]]
}

pub fn from_local(u: f64, v: f64) -> [f64; 2] {
    [ORIGIN[0] + AXIS[0] * u - AXIS[1] * v, ORIGIN[1] + AXIS[1] * u + AXIS[0] * v]
}

pub fn deck_height(u: f64) -> f64 {
    if u >= RAMP_LENGTH {
        0.0
    } else if u > 0.0 {
        let left = RAMP_LENGTH - u;
        if left < RAMP_EASE { (RAMP_SLOPE * (left * left)) / 2.0 / RAMP_EASE } else { RAMP_SLOPE * (left - RAMP_EASE / 2.0) }
    } else {
        9.0 - (9.0 - HEIGHT_AT_START) * js::exp((u * RAMP_SLOPE) / (9.0 - HEIGHT_AT_START))
    }
}

pub fn deck_width(u: f64) -> f64 {
    if u > 0.0 {
        lerp(17.5, 16.85, u / 181.0)
    } else if u > -363.5 {
        lerp(17.5, 17.6, -u / 363.5)
    } else {
        lerp(17.6, 16.4, clamp01((-u - 363.5) / 266.0))
    }
}

pub fn side_shift(u: f64) -> f64 {
    if u > 0.0 {
        0.0
    } else if u > -363.4 {
        (u / 363.4) * 0.8
    } else {
        -0.8 - 0.5 * clamp01((-u - 363.4) / 266.0)
    }
}

pub fn pier_stations() -> Vec<f64> {
    let far = (0..11).map(|i| FAR_END_U + PIER_STEP * f64::from(11 - i));
    std::iter::once(FIRST_PIER_U).chain(far).collect()
}

/// Контур съезда: x, y подряд.
pub fn ramp_footprint() -> Vec<f64> {
    [[-58.0, -9.0], [172.0, -9.0], [172.0, 26.4], [-58.0, 26.4]].into_iter().flat_map(|[u, v]| from_local(u, v)).collect()
}

/// Высота проезда: к дальнему берегу настил опускается.
fn ramp_height(u: f64) -> f64 {
    js::min(deck_height(u), 9.0 * (1.0 - js::exp(-js::max(0.0, u - FAR_END_U) * 0.00764)))
}

struct Approach {
    lanes: u32,
    street: &'static str,
    points: &'static [f64],
}

const APPROACHES: [Approach; 4] = [
    Approach {
        lanes: 2, street: "Заневский проспект", points: &[4713.0, -1320.0, 4733.3, -1313.8, 4806.3, -1291.4, 4900.7, -1262.4]
    },
    Approach {
        lanes: 2,
        street: "Заневский проспект",
        points: &[
            4900.7, -1262.4, 4905.0, -1261.3, 4910.6, -1262.0, 4915.6, -1265.2, 4918.6, -1270.0, 4919.5, -1276.0, 4918.0, -1284.0, 4912.25,
            -1290.0,
        ],
    },
    Approach {
        lanes: 1,
        street: "Заневский проспект",
        points: &[
            4933.0, -1344.0, 4940.2, -1340.0, 4946.0, -1336.2, 4951.2, -1332.2, 4955.2, -1328.4, 4985.0, -1297.8, 4997.2, -1284.6, 5005.5,
            -1272.0,
        ],
    },
    Approach {
        lanes: 2, street: "Малоохтинский проспект", points: &[4659.75, -1175.0, 4673.0, -1128.0, 4677.75, -1112.0]
    },
];

fn is_same_spot(a: [f64; 2], b: [f64; 2]) -> bool {
    length2(a[0] - b[0], a[1] - b[1]) < 1.2
}

/// Ближайший узел соседней улицы, чтобы подъезд сошёлся с ней точка в точку.
fn snap_to_road(roads: &[Road], at: [f64; 2]) -> [f64; 2] {
    let is_around = |road: &&Road| {
        let start = road.first_point();
        road.class < 5 && (start[0] - at[0]).abs() < 700.0 && (start[1] - at[1]).abs() < 700.0
    };
    let mut points = roads.iter().filter(is_around).flat_map(|road| (0..road.point_count()).map(|i| road.point(i)));
    points.find(|&point| is_same_spot(point, at)).unwrap_or(at)
}

fn add_approaches(roads: &mut Vec<Road>, names: &[String]) {
    for approach in &APPROACHES {
        let mut points: Vec<f32> = approach.points.iter().map(|&v| v as f32).collect();
        let last = points.len() - 2;
        for end in [0, last] {
            let [x, y] = snap_to_road(roads, [points[end].into(), points[end + 1].into()]);
            (points[end], points[end + 1]) = (x as f32, y as f32);
        }
        let ends = [0, last].map(|end| [f64::from(points[end]), f64::from(points[end + 1])]);
        let exists = roads
            .iter()
            .any(|road| road.is_one_way && is_same_spot(road.first_point(), ends[0]) && is_same_spot(road.last_point(), ends[1]));
        if !exists {
            roads.push(Road {
                index: roads.len(),
                class: 4,
                is_one_way: true,
                width: if approach.lanes > 1 { 7.5 } else { 5.5 },
                lane_count: approach.lanes,
                name_index: names.iter().position(|name| name == approach.street).map_or(0, |index| index + 1),
                points,
                ..Road::default()
            });
        }
    }
}

/// Добавляет дороге точки с нужным шагом и ставит в них высоту настила.
fn densify_and_lift(road: &mut Road, step_at: impl Fn(f64) -> f64, height_at: impl Fn(f64) -> f64) {
    let (mut points, mut heights) = (Vec::new(), Vec::new());
    let mut add = |x: f64, y: f64| {
        points.extend([x as f32, y as f32]);
        heights.push(height_at(to_local(x, y)[0]) as f32);
    };
    for i in 0..road.point_count() {
        let [x, y] = road.point(i);
        add(x, y);
        if i + 1 == road.point_count() {
            break;
        }
        let [next_x, next_y] = road.point(i + 1);
        let middle_u = (to_local(x, y)[0] + to_local(next_x, next_y)[0]) / 2.0;
        let steps = (length2(next_x - x, next_y - y) / step_at(middle_u)).ceil();
        for k in 1..steps as u32 {
            let part = f64::from(k) / steps;
            add(lerp(x, next_x, part), lerp(y, next_y, part));
        }
    }
    road.points = points;
    road.heights = Some(heights);
}

fn lift_carriageway(road: &mut Road) {
    let [first, last] = [road.first_point(), road.last_point()];
    if first[0] < 4100.0 || first[0] > 5000.0 || first[1] < -1700.0 || first[1] > -1200.0 {
        return;
    }
    let [start_u, start_v] = to_local(first[0], first[1]);
    let [end_u, end_v] = to_local(last[0], last[1]);
    if road.class == 6 && road.is_bridge && start_u > 10.0 && start_u < 60.0 && start_v > -15.0 && start_v < 32.0 {
        road.has_own_deck = true;
        return;
    }
    if (end_u - start_u).abs() < 20.0 || (end_v - start_v).abs() > 6.0 {
        return;
    }
    let (low_u, high_u) = (js::min(start_u, end_u), js::max(start_u, end_u));
    let half = if start_v > 8.0 { 2 } else { 1 };
    if road.is_bridge && road.is_over_water && high_u < 8.0 && start_v > -14.0 && start_v < 30.0 {
        if road.class < 3 {
            road.nevsky_half = half;
            densify_and_lift(road, |u| if u > -110.0 { 2.6 } else { 15.0 }, ramp_height);
        } else {
            road.has_own_deck = true;
            let heights = (0..road.point_count()).map(|i| {
                let [x, y] = road.point(i);
                ramp_height(to_local(x, y)[0]) as f32
            });
            road.heights = Some(heights.collect());
        }
    } else if !road.is_bridge && road.class == 1 && low_u > -3.0 && high_u < 185.0 && low_u < 3.0 && start_v > -3.0 && start_v < 21.0 {
        road.nevsky_half = half;
        densify_and_lift(road, |_| 6.0, deck_height);
    }
}

/// Подъезды, высоты и настилы дорог моста.
pub(crate) fn add_bridge_roads(roads: &mut Vec<Road>, names: &[String]) {
    add_approaches(roads, names);
    for road in roads.iter_mut() {
        lift_carriageway(road);
    }
    let mut add_deck = |width: f64, stations: &[[f64; 3]]| {
        roads.push(Road {
            index: roads.len(),
            class: 6,
            is_bridge: true,
            width,
            points: stations.iter().flat_map(|&[u, v, _]| from_local(u, v)).map(|v| v as f32).collect(),
            heights: Some(stations.iter().map(|station| station[2] as f32).collect()),
            has_own_deck: true,
            ..Road::default()
        });
    };
    let line = |to_u: u32, side: &dyn Fn(f64) -> f64| -> Vec<[f64; 3]> {
        (0..=to_u).step_by(6).map(|u| [u.into(), side(u.into()), deck_height(u.into())]).collect()
    };
    let middle = |u: f64| (deck_width(u) + side_shift(u)) / 2.0;
    add_deck(3.1, &line(168, &|_| -7.05));
    add_deck(3.1, &line(168, &|u| deck_width(u) + 7.05));
    add_deck(6.4, &line(174, &middle));
    let mut over_water = Vec::new();
    let mut u = FAR_END_U + 1.0;
    while u <= 0.1 {
        over_water.push([js::min(0.0, u), middle(u), ramp_height(u)]);
        u += if u > -100.0 { 3.0 } else { 15.0 };
    }
    over_water.push([0.0, 8.75, deck_height(0.0)]);
    add_deck(6.4, &over_water);
    for side in [-10.6, 28.1] {
        let top = deck_height(32.0);
        add_deck(2.4, &[[STAIR_STATIONS[2] - 1.3, side, top], [STAIR_STATIONS[1], side, top], [STAIR_STATIONS[0], side, 0.0]]);
    }
}
