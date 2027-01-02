//! Высоты съездов и эстакад, которых нет в пакете.

use super::buildings::Buildings;
use super::pack::unzigzag;
use super::roads::Road;
use crate::js;
use crate::math::length2;

const PACKED_PROFILES: &str = include_str!("../../data/road-profiles.txt");

/// Дом, низ и верх в четвертях метра.
const BUILDING_HEIGHTS: [(usize, u16, u16); 24] = [
    (714, 51, 55),
    (720, 51, 55),
    (2106, 18, 31),
    (7221, 18, 31),
    (16667, 0, 13),
    (18253, 18, 31),
    (33001, 18, 21),
    (33520, 0, 14),
    (34309, 18, 21),
    (34337, 18, 21),
    (38586, 0, 26),
    (42628, 18, 31),
    (44212, 18, 21),
    (49103, 18, 34),
    (55968, 18, 34),
    (87970, 0, 22),
    (87972, 0, 17),
    (92579, 0, 0),
    (92581, 0, 0),
    (92585, 0, 0),
    (95486, 23, 26),
    (95487, 20, 23),
    (108288, 0, 14),
    (115731, 18, 21),
];
const THREE_METRE_BUILDINGS: [usize; 3] = [85191, 86735, 86736];

const HIDDEN_ROADS: [usize; 7] = [383, 394, 416, 419, 459, 2222, 3762];

/// Мост ли это и точки: x, y, высота.
const EXTRA_LINKS: [(bool, &[[f64; 3]]); 4] = [
    (false, &[[4164.5, -1602.2, 5.32], [4104.0, -1627.2, 1.66], [4066.0, -1643.0, 0.15]]),
    (false, &[[7402.0, -6960.5, 0.0], [7439.0, -6942.3, 1.32], [7476.0, -6924.0, 3.65]]),
    (
        true,
        &[
            [7476.0, -6924.0, 3.65],
            [7504.5, -6910.0, 5.32],
            [7511.7, -6906.5, 5.57],
            [7590.2, -6868.0, 5.59],
            [7647.2, -6840.0, 6.94],
            [7682.9, -6822.4, 6.36],
            [7711.4, -6808.4, 5.6],
            [7804.2, -6762.9, 5.54],
            [7825.6, -6752.4, 4.35],
        ],
    ),
    (false, &[[7825.6, -6752.4, 4.35], [7903.9, -6712.4, 0.04], [7911.0, -6708.8, 0.0]]),
];

/// Числа переменной длины, записанные буквами base64.
pub(super) struct LetterStream<'a> {
    letters: std::iter::Peekable<std::str::Bytes<'a>>,
}

impl<'a> LetterStream<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { letters: text.bytes().peekable() }
    }

    pub fn is_over(&mut self) -> bool {
        self.letters.peek().is_none()
    }

    pub fn unsigned(&mut self) -> u64 {
        let (mut value, mut shift) = (0, 0);
        for letter in self.letters.by_ref() {
            let digit = u64::from(match letter {
                b'a'..=b'z' => letter - 71,
                b'A'..=b'Z' => letter - 65,
                b'0'..=b'9' => letter + 4,
                b'+' => 62,
                _ => 63,
            });
            value |= (digit & 31) << shift;
            shift += 5;
            if digit < 32 {
                break;
            }
        }
        value
    }

    pub fn signed(&mut self) -> i64 {
        unzigzag(self.unsigned())
    }
}

/// Высота в дециметрах на расстоянии от начала дороги.
struct HeightKey {
    along: f64,
    height: f64,
}

fn read_keys(stream: &mut LetterStream<'_>) -> Vec<HeightKey> {
    let (mut along, mut height) = (0, 0);
    let count = stream.unsigned();
    let read = |_| {
        along += stream.unsigned();
        height += stream.signed();
        HeightKey { along: along as f64, height: height as f64 }
    };
    (0..count).map(read).collect()
}

fn height_at(keys: &[HeightKey], distance: f64) -> f64 {
    let after = (1..keys.len() - 1).find(|&i| keys[i].along >= distance).unwrap_or(keys.len().max(2) - 1);
    let (before, after) = (&keys[after - 1], &keys[after]);
    let part = js::clamp((distance - before.along) / js::or(after.along - before.along, 1.0), 0.0, 1.0);
    (before.height + (after.height - before.height) * part) / 10.0
}

/// Ставит дороге высоты и добавляет точки там, где высота меняется посреди отрезка.
fn apply_profile(road: &mut Road, keys: &[HeightKey]) {
    let (mut points, mut heights) = (Vec::new(), Vec::new());
    let mut peak = 0.0;
    let mut add = |x: f64, y: f64, distance: f64| {
        let height = height_at(keys, distance);
        points.extend([x as f32, y as f32]);
        heights.push(height as f32);
        if height > peak {
            peak = height;
        }
    };
    let (mut walked, mut next_key) = (0.0, 0);
    for i in 0..road.point_count() {
        let [x, y] = road.point(i);
        add(x, y, walked);
        if i + 1 == road.point_count() {
            break;
        }
        let [next_x, next_y] = road.point(i + 1);
        let (dx, dy) = (next_x - x, next_y - y);
        let length = length2(dx, dy);
        while next_key < keys.len() && keys[next_key].along <= walked + 1.5 {
            next_key += 1;
        }
        while next_key < keys.len() && keys[next_key].along < walked + length - 1.5 {
            let along = keys[next_key].along;
            let t = (along - walked) / length;
            add(x + dx * t, y + dy * t, along);
            next_key += 1;
        }
        walked += length;
    }
    road.points = points;
    road.heights = Some(heights);
    if road.is_bridge {
        road.peak_height = js::max(road.peak_height, peak);
    }
}

pub(super) fn apply_road_profiles(roads: &mut Vec<Road>, buildings: &mut Buildings) {
    let mut stream = LetterStream::new(PACKED_PROFILES);
    let mut index = 0;
    while !stream.is_over() {
        index += stream.unsigned() as usize;
        let keys = read_keys(&mut stream);
        apply_profile(&mut roads[index], &keys);
    }
    for (building, base, top) in BUILDING_HEIGHTS {
        buildings.base_height_quarters[building] = base;
        buildings.height_quarters[building] = top;
    }
    for building in THREE_METRE_BUILDINGS {
        buildings.height_quarters[building] = 12;
    }
    for road in HIDDEN_ROADS {
        roads[road].has_own_deck = true;
    }
    for (is_bridge, stations) in EXTRA_LINKS {
        roads.push(ramp(roads.len(), is_bridge, 6.0, stations));
    }
}

/// Съезд, которого нет в пакете.
pub(super) fn ramp(index: usize, is_bridge: bool, width: f64, stations: &[[f64; 3]]) -> Road {
    Road {
        index,
        class: 5,
        track_lift: 0.05,
        is_bridge,
        width,
        points: stations.iter().flat_map(|&[x, y, _]| [x as f32, y as f32]).collect(),
        heights: Some(stations.iter().map(|station| station[2] as f32).collect()),
        ..Road::default()
    }
}
