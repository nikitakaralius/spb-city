//! Ручные правки дорог, высот мостов и кромок воды.

use std::collections::HashMap;

use indexmap::IndexMap;

use super::ceiling::BridgeCeiling;
use super::layers::WaterPolygon;
use super::road_profiles::ramp;
use super::roads::{Curb, Road};
use crate::js;
use crate::math::length2;

/// Настил, которого нет в пакете: прямоугольник от начала до конца и высоты в трёх точках.
struct ExtraDeck {
    start: [f64; 2],
    end: [f64; 2],
    width: f64,
    middle_height: f64,
}

fn extra_decks() -> Vec<ExtraDeck> {
    let deck = |start, end, width, middle_height| ExtraDeck { start, end, width, middle_height };
    let mut decks = vec![
        deck([190.6, 81.2], [209.7, 79.9], 13.9, 0.8),
        deck([192.4, 105.6], [211.9, 104.4], 15.9, 0.8),
        deck([193.6, 120.9], [213.1, 119.8], 15.9, 0.8),
        deck([195.3, 139.3], [214.0, 138.8], 2.4, 0.8),
    ];
    for i in 0..4 {
        let along = 9.0 + 15.3 * f64::from(i);
        let x = -416.0 + 0.906 * along;
        let y = -829.3 + 0.422 * along;
        decks.push(deck([x - 0.3, y + 0.6], [x + 7.5, y - 15.1], 16.3, 0.6));
    }
    decks.push(deck([583.3, -434.0], [594.4, -436.3], 19.4, 0.0));
    decks.push(deck([579.9, -450.5], [590.9, -453.2], 15.4, 0.0));
    decks.push(deck([576.7, -465.0], [587.8, -467.8], 15.4, 0.0));
    decks
}

impl ExtraDeck {
    fn holds(&self, x: f64, y: f64, margin: f64) -> bool {
        let (px, py) = (x - self.start[0], y - self.start[1]);
        if px.abs() > 40.0 || py.abs() > 40.0 {
            return false;
        }
        let (dx, dy) = (self.end[0] - self.start[0], self.end[1] - self.start[1]);
        let length = length2(dx, dy);
        let along = (px * dx + py * dy) / length;
        let across = (px * dy - py * dx) / length;
        along > -2.0 && along < length + 2.0 && across.abs() < self.width / 2.0 + margin
    }
}

/// Стоит ли точка на одном из добавленных настилов.
pub fn is_on_extra_deck(x: f64, y: f64, margin: f64) -> bool {
    extra_decks().iter().any(|deck| deck.holds(x, y, margin))
}

/// Боковой отгиб дороги: на каком отрезке, откуда, докуда и на сколько метров.
struct Bulge {
    segment: usize,
    from: f64,
    to: f64,
    offset: f64,
}

/// Вставляет в дороги точки боковых отгибов.
fn apply_bulges(roads: &mut [Road]) {
    let bulge = |segment, from, to, offset| Bulge { segment, from, to, offset };
    let bends = [
        ([-672.5, -172.3], vec![bulge(0, 70.0, 119.0, 3.6), bulge(1, 42.0, 85.0, 2.2)]),
        ([-416.8, -213.3], vec![bulge(0, 163.0, 205.0, 1.6)]),
    ];
    for (start, bulges) in bends {
        for road in roads.iter_mut() {
            if !road.starts_at(start) || road.width != 7.5 || road.heights.is_some() || road.class != 3 {
                continue;
            }
            let mut points = Vec::new();
            for i in 0..road.point_count() {
                let [x, y] = road.point(i);
                points.extend([x as f32, y as f32]);
                if i + 1 == road.point_count() {
                    break;
                }
                let [next_x, next_y] = road.point(i + 1);
                let (dx, dy) = (next_x - x, next_y - y);
                let length = length2(dx, dy);
                let (ux, uy) = (dx / length, dy / length);
                for bulge in bulges.iter().filter(|bulge| bulge.segment == i) {
                    let stations = [(bulge.from - 20.0, 0.0), (bulge.from, bulge.offset), (bulge.to, bulge.offset), (bulge.to + 20.0, 0.0)];
                    for (along, shift) in stations {
                        points.extend([(x + ux * along + uy * shift) as f32, (y + uy * along - ux * shift) as f32]);
                    }
                }
            }
            road.points = points;
        }
    }
}

/// Высоты дороги, найденной по первой точке. `end_y` отличает дороги с общим началом.
struct HeightFix {
    start: [f64; 2],
    end_y: Option<f64>,
    heights: &'static [f64],
}

const fn heights_from(start: [f64; 2], heights: &'static [f64]) -> HeightFix {
    HeightFix { start, end_y: None, heights }
}

const fn heights_between(start: [f64; 2], end_y: f64, heights: &'static [f64]) -> HeightFix {
    HeightFix { start, end_y: Some(end_y), heights }
}

const HEIGHT_FIXES: [HeightFix; 15] = [
    heights_from([1892.0, 1487.3], &[5.6, 5.4, 5.1, 4.9, 4.7, 4.5, 4.4, 4.3, 4.2, 4.2]),
    heights_between([1906.8, 1604.8], 1616.8, &[4.2, 4.2]),
    heights_from([1906.8, 1616.8], &[4.2, 4.0]),
    heights_from([1896.8, 1631.0], &[4.0, 4.2]),
    heights_from([1909.75, 1641.75], &[4.0, 3.9]),
    heights_between([1910.25, 1645.0], 1663.25, &[3.9]),
    heights_between([1910.25, 1645.0], 1869.5, &[3.9, 3.55, 3.2, 2.85, 2.45, 2.05, 1.6, 1.15, 0.85, 0.8]),
    heights_from([1895.3, 1619.3], &[4.2, 4.2]),
    heights_from([1892.8, 1607.3], &[4.2, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.9, 5.2]),
    heights_from([1811.0, 1650.3], &[0.0, 3.3, 3.6, 3.8, 3.9]),
    heights_from([1888.5, 1620.8], &[3.9, 4.1, 4.2]),
    heights_between([1906.8, 1604.8], 1614.8, &[4.2, 4.1, 3.9]),
    heights_from([1915.5, 1614.8], &[3.9, 3.6, 3.4, 3.2, 0.0, 0.0]),
    heights_from([1884.8, 1618.8], &[0.0, 0.0, 0.0, 0.0]),
    heights_from([1916.5, 1609.5], &[0.0, 0.0, 0.0]),
];

fn apply_height_fixes(road: &mut Road) {
    for fix in &HEIGHT_FIXES {
        if !road.starts_at(fix.start) || fix.end_y.is_some_and(|end_y| (road.last_point()[1] - end_y).abs() >= 0.6) {
            continue;
        }
        if fix.heights.len() == 6 && road.point_count() == 5 {
            road.points.splice(8..8, [2009.6_f32, 1600.2]);
        }
        let count = road.point_count();
        let heights = road.heights.get_or_insert_with(|| vec![0.0; count]);
        for (height, &fixed) in heights.iter_mut().zip(fix.heights) {
            *height = fixed as f32;
        }
        road.is_dry |= road.is_bridge && road.class < 6;
    }
}

/// Бортики дороги, найденной по первой точке. Без числа точек подходит любая дорога длиннее десяти.
struct CurbFix {
    start: [f64; 2],
    point_count: Option<usize>,
    curbs: &'static [Curb],
}

const fn curb(side: f64, from: f64, to: f64) -> Curb {
    Curb { side, from, to }
}

const CURB_FIXES: [CurbFix; 6] = [
    CurbFix { start: [1910.25, 1645.0], point_count: None, curbs: &[curb(-1.0, 1.55, 11.0)] },
    CurbFix { start: [1910.25, 1645.0], point_count: Some(7), curbs: &[curb(-1.0, 0.65, 6.0), curb(1.0, 1.6, 6.0)] },
    CurbFix { start: [1970.0, 1872.75], point_count: None, curbs: &[curb(-1.0, 8.0, 16.0)] },
    CurbFix { start: [1902.0, 1666.75], point_count: Some(5), curbs: &[curb(-1.0, 0.55, 4.0)] },
    CurbFix { start: [1888.25, 1657.75], point_count: Some(4), curbs: &[curb(-1.0, 0.0, 2.35)] },
    CurbFix { start: [1888.25, 1657.75], point_count: Some(11), curbs: &[curb(-1.0, 0.0, 7.0), curb(1.0, 0.0, 7.0)] },
];

fn apply_curb_fixes(road: &mut Road) {
    let count = road.point_count();
    for fix in &CURB_FIXES {
        if road.starts_at(fix.start) && fix.point_count.map_or(count > 10, |expected| count == expected) {
            road.curbs = fix.curbs.to_vec();
        }
    }
}

/// Съезд с Троицкого моста, которого нет в пакете: x, y, высота.
const RAMP: [[f64; 3]; 14] = [
    [1900.0, 1615.0, 4.2],
    [1901.6, 1629.0, 4.0],
    [1903.4, 1643.0, 4.0],
    [1904.8, 1649.0, 3.85],
    [1906.1, 1656.75, 3.4],
    [1907.5, 1666.75, 3.0],
    [1908.6, 1674.5, 2.6],
    [1909.6, 1682.25, 2.2],
    [1911.5, 1689.75, 1.8],
    [1913.7, 1697.25, 1.4],
    [1916.0, 1705.0, 1.0],
    [1920.0, 1716.75, 0.8],
    [1924.2, 1728.5, 0.8],
    [1928.4, 1740.25, 0.6],
];

fn apply_manual_fixes(roads: &mut Vec<Road>) {
    for road in roads.iter_mut().filter(|road| road.class == 1 || road.class == 6) {
        apply_height_fixes(road);
    }
    if roads.iter().any(|road| road.starts_at([1896.8, 1631.0])) {
        let stations = RAMP.map(|[x, y, height]| [x, y, height - 0.03]);
        for (range, is_bridge) in [(0..=1, false), (1..=2, true), (2..=13, false)] {
            roads.push(ramp(roads.len(), is_bridge, 5.0, &stations[range]));
        }
    }
    for road in roads.iter_mut().filter(|road| road.class == 1 || road.class == 4) {
        apply_curb_fixes(road);
    }
    join_narrow_bridge(roads);
}

/// Узкий мост начинается вместе с главным и повторяет его высоты, пока они идут рядом.
fn join_narrow_bridge(roads: &mut [Road]) {
    const START: [f64; 2] = [-5534.0, 2688.0];
    const JOINT: usize = 11;
    let narrow = roads.iter().position(|road| road.width == 5.5 && road.is_bridge && road.starts_at(START));
    let main = roads.iter().find(|road| road.class == 0 && road.is_bridge && road.starts_at(START) && road.point(1)[1] < 2688.0);
    let (Some(narrow), Some(Some(main))) = (narrow, main.map(|road| road.heights.clone())) else { return };
    let Some(heights) = &mut roads[narrow].heights else { return };
    if f64::from(main[0]) - f64::from(heights[0]) <= 3.0 {
        return;
    }
    let last = heights.len() - 1;
    let (joint_height, end_height) = (f64::from(main[JOINT]), f64::from(heights[last]));
    for (i, height) in heights.iter_mut().enumerate() {
        *height = if i <= JOINT {
            main[i]
        } else {
            (joint_height + ((end_height - joint_height) * (i - JOINT) as f64) / (last - JOINT) as f64) as f32
        };
    }
}

/// Все мосты, сошедшиеся концами выше земли, получают общую высшую точку.
fn share_peak_heights(roads: &mut [Road]) {
    for road in roads.iter_mut().filter(|road| road.is_bridge) {
        if let Some(heights) = &road.heights {
            road.peak_height = heights.iter().fold(0.0, |peak, &height| if height > peak { height } else { peak }).into();
        }
    }
    let raised_ends = |road: &Road| {
        let ends = [0, road.point_count() - 1].into_iter().filter(|&end| road.height(end) > 1.0);
        ends.map(|end| road.point(end).map(|v| js::round(v * 4.0) as i64)).collect::<Vec<_>>()
    };
    let bridges = roads.iter().filter(|road| road.heights.is_some() && road.is_bridge && road.class != 6);
    let bridges: Vec<(usize, Vec<[i64; 2]>)> = bridges.map(|road| (road.index, raised_ends(road))).collect();
    let mut joints: HashMap<[i64; 2], f64> = HashMap::new();
    for _ in 0..4 {
        for (road, ends) in &bridges {
            for end in ends {
                let highest = joints.entry(*end).or_default();
                *highest = js::max(roads[*road].peak_height, *highest);
                roads[*road].peak_height = *highest;
            }
        }
    }
}

fn lower_to_ceiling(roads: &mut [Road]) {
    let Some(ceiling) = BridgeCeiling::new(roads) else { return };
    for road in roads.iter_mut().filter(|road| BridgeCeiling::is_low_bridge(road)) {
        let Some(heights) = &road.heights else { continue };
        let lowered = heights.iter().enumerate().map(|(i, &height)| {
            let [x, y] = road.point(i);
            ceiling.limit(x, y, height.into()) as f32
        });
        road.heights = Some(lowered.collect());
    }
}

const BANK_UNDER_DECK: u8 = 4;

fn mark_banks_under_decks(water: &mut IndexMap<usize, Vec<WaterPolygon>>) {
    let decks = extra_decks();
    for polygon in water.values_mut().flatten() {
        let points: Vec<[f64; 2]> = polygon.outline.as_chunks::<2>().0.iter().map(|point| [point[0].into(), point[1].into()]).collect();
        for (i, kind) in polygon.bank_kinds.iter_mut().enumerate() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            let (x, y) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
            if *kind != 0 && decks.iter().any(|deck| deck.holds(x, y, 0.3)) {
                *kind = BANK_UNDER_DECK;
            }
        }
    }
}

pub(super) fn fix_roads_and_water(roads: &mut Vec<Road>, water: &mut IndexMap<usize, Vec<WaterPolygon>>) {
    apply_bulges(roads);
    apply_manual_fixes(roads);
    for road in roads.iter_mut() {
        let [x, y] = road.first_point();
        if road.width == 9.0 && length2(x - 464.3, y + 811.5) < 0.6 {
            road.width = 7.2;
            road.max_sidewalk_offset = Some(0.8);
        }
    }
    for road in roads.iter_mut().filter(|road| road.is_bridge) {
        let is_near = |[x, y]: [f64; 2], reach| (x - 581.0).abs() < 16.0 && (y + 455.0).abs() < reach;
        if !is_near(road.first_point(), 40.0) {
            continue;
        }
        let lowered: Vec<bool> = (0..road.point_count()).map(|i| is_near(road.point(i), 31.5)).collect();
        for (height, lowered) in road.heights.iter_mut().flatten().zip(lowered) {
            *height = if lowered { 0.0 } else { *height };
        }
    }
    for deck in extra_decks() {
        let middle = [(deck.start[0] + deck.end[0]) / 2.0, (deck.start[1] + deck.end[1]) / 2.0];
        roads.push(Road {
            index: roads.len(),
            class: 6,
            is_bridge: true,
            is_over_water: true,
            width: deck.width,
            points: [deck.start, middle, deck.end].iter().flatten().map(|&v| v as f32).collect(),
            heights: Some(vec![0.0, deck.middle_height as f32, 0.0]),
            is_extra_deck: true,
            ..Road::default()
        });
    }
    share_peak_heights(roads);
    lower_to_ceiling(roads);
    mark_banks_under_decks(water);
}
