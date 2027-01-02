use std::f64::consts::PI;

use shared::city::{Lot, PowerLine, decode_base64};
use shared::js::{cos, min, or, round, sin};
use shared::math::length2;

/// Площадка: двор, стоянка, детская.
#[derive(Clone, Debug)]
pub struct TileLot {
    pub lot: Lot,
    /// Из дополнительного набора, а не с карты.
    pub is_extra: bool,
}

/// Пешеходная дорожка, точки подряд: x, y, x, y.
#[derive(Clone, Debug)]
pub struct PathStrip {
    pub kind: u8,
    pub points: Box<[f64]>,
    pub is_extra: bool,
}

impl PathStrip {
    pub fn points(&self) -> impl ExactSizeIterator<Item = [f64; 2]> + Clone {
        self.points.chunks_exact(2).map(|point| [point[0], point[1]])
    }
}

/// Отрезок провода: x, y и высота.
#[derive(Clone, Copy, Debug)]
pub struct PowerWire {
    pub from: [f64; 3],
    pub to: [f64; 3],
}

/// Спальные районы: меньший угол и больший.
const SLEEPING_DISTRICTS: [[f64; 4]; 6] = [
    [-3500.0, 12000.0, 10500.0, 16500.0],
    [5300.0, 10700.0, 10500.0, 16500.0],
    [9900.0, -5800.0, 13300.0, -1400.0],
    [13300.0, -3000.0, 17400.0, 2500.0],
    [2800.0, -16200.0, 7200.0, -12200.0],
    [-8500.0, 7500.0, -4000.0, 11500.0],
];

pub fn is_sleeping_district(x: f64, y: f64) -> bool {
    SLEEPING_DISTRICTS.iter().any(|&[x0, y0, x1, y1]| x > x0 && x < x1 && y > y0 && y < y1)
}

/// Место машины на стоянке.
#[derive(Clone, Copy, Debug)]
pub struct ParkingSpot {
    pub at: [f64; 2],
    pub direction: [f64; 2],
    /// Машина стоит поперёк площадки.
    pub is_across: bool,
}

fn is_inside(outline: &[[f64; 2]], [x, y]: [f64; 2]) -> bool {
    let mut is_in = false;
    let mut last = outline.len().wrapping_sub(1);
    for (i, a) in outline.iter().enumerate() {
        let b = outline[last];
        if (a[1] > y) != (b[1] > y) && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0] {
            is_in = !is_in;
        }
        last = i;
    }
    is_in
}

/// Места машин внутри площадки, вдоль или поперёк.
pub fn parking_spots(lot: &Lot) -> Vec<ParkingSpot> {
    let mut spots = Vec::new();
    let (c, s) = (cos(lot.angle), sin(lot.angle));
    let (half_length, half_width) = (lot.length / 2.0, lot.width / 2.0);
    let to_world = |along: f64, across: f64| [lot.x + along * c - across * s, lot.y + along * s + across * c];
    if lot.width < 4.2 {
        let mut along = -half_length + 3.1;
        while along < half_length - 2.9 {
            let at = to_world(along, 0.0);
            if is_inside(&lot.outline, at) {
                spots.push(ParkingSpot { at, direction: [c, s], is_across: false });
            }
            along += 5.9;
        }
        return spots;
    }
    let mut rows = Vec::new();
    if lot.width < 7.0 {
        rows.push(0.0);
    } else {
        let mut across = -half_width + 2.6;
        while across < half_width - 2.2 {
            rows.push(across);
            across += if rows.len() % 2 == 0 { 5.2 } else { 11.3 };
        }
    }
    let depth = if lot.width < 5.2 { 0.8 } else { 1.0 };
    for across in rows {
        let mut along = -half_length + 1.4;
        while along < half_length - 1.2 {
            let corners = [[-1.1, -2.0], [1.1, -2.0], [1.1, 2.0], [-1.1, 2.0]];
            if corners.iter().all(|&[x, y]| is_inside(&lot.outline, to_world(along + x, across + y * depth))) {
                spots.push(ParkingSpot { at: to_world(along, across), direction: [-s, c], is_across: true });
            }
            along += 2.6;
        }
    }
    spots
}

/// Провисающие провода линий электропередачи, отрезками.
pub(super) fn power_wires(lines: &[PowerLine]) -> Vec<PowerWire> {
    const WIRES: [[f64; 2]; 7] = [[-4.4, 18.3], [4.4, 18.3], [-6.4, 23.8], [6.4, 23.8], [-4.0, 29.3], [4.0, 29.3], [0.0, 37.0]];
    let mut wires = Vec::new();
    for PowerLine { is_high_voltage, path } in lines {
        let scale = if *is_high_voltage { 1.2 } else { 1.0 };
        let normal_at = |i: usize| {
            let (before, after) = (path[i.saturating_sub(1)], path[(i + 1).min(path.len() - 1)]);
            let length = or(length2(after[0] - before[0], after[1] - before[1]), 1.0);
            [(after[1] - before[1]) / length, -(after[0] - before[0]) / length]
        };
        for i in 1..path.len() {
            let (a, b) = (path[i - 1], path[i]);
            let (at_a, at_b) = (normal_at(i - 1), normal_at(i));
            let span = length2(b[0] - a[0], b[1] - a[1]);
            if span > 700.0 {
                continue;
            }
            for [side, height] in WIRES {
                let sag = min(7.0, span * span * 0.00011);
                let point = |t: f64| {
                    let across = |axis: usize| a[axis] + (b[axis] - a[axis]) * t + (at_a[axis] * (1.0 - t) + at_b[axis] * t) * side * scale;
                    [across(0), across(1), height * scale - sag * 4.0 * t * (1.0 - t)]
                };
                wires.extend((0..6).map(|k| PowerWire { from: point(f64::from(k) / 6.0), to: point(f64::from(k + 1) / 6.0) }));
            }
        }
    }
    wires
}

struct ByteReader {
    bytes: std::vec::IntoIter<u8>,
}

impl ByteReader {
    fn unsigned(&mut self) -> u64 {
        let (mut value, mut shift) = (0, 0);
        for byte in self.bytes.by_ref() {
            value |= u64::from(byte & 127) << shift;
            shift += 7;
            if byte < 128 {
                break;
            }
        }
        value
    }

    fn step(&mut self) -> f64 {
        let packed = self.unsigned();
        let half = packed.div_ceil(2) as f64;
        (if packed & 1 == 1 { -half } else { half }) / 2.0
    }
}

/// Дополнительные площадки и изогнутые дорожки, которых нет на карте.
pub(super) fn extra_lots_and_paths(packed: &str) -> (Vec<TileLot>, Vec<PathStrip>) {
    let mut reader = ByteReader { bytes: decode_base64(packed.trim_end()).into_iter() };
    let [mut x, mut y] = [0.0; 2];
    let mut lots = Vec::new();
    for _ in 0..reader.unsigned() {
        let header = reader.unsigned();
        let kind = (header & 1) as u8;
        let length = (header >> 1) as f64;
        let width = if kind == 1 { min(12.0, length * 0.7) } else { 5.3 };
        x += reader.step();
        y += reader.step();
        let angle = (reader.unsigned() as f64 / 128.0) * PI;
        let (c, s) = (cos(angle), sin(angle));
        let corner = |[side_x, side_y]: [f64; 2]| {
            [x + (c * side_x * length) / 2.0 - (s * side_y * width) / 2.0, y + (s * side_x * length) / 2.0 + (c * side_y * width) / 2.0]
        };
        let outline = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(corner).to_vec();
        lots.push(TileLot { lot: Lot { kind, x, y, length, width, angle, outline }, is_extra: true });
    }
    [x, y] = [0.0; 2];
    let mut paths = Vec::new();
    for _ in 0..reader.unsigned() {
        x += reader.step();
        y += reader.step();
        let end_x = x + reader.step();
        let end_y = y + reader.step();
        let (dx, dy) = (end_x - x, end_y - y);
        let distance = or(length2(dx, dy), 1.0);
        let bend = (((round(x) * 7.0 + round(end_y) * 13.0).abs() % 100.0) / 100.0 - 0.5) * min(3.0, distance * 0.12);
        let bend_x = (-dy / distance) * bend;
        let bend_y = (dx / distance) * bend;
        let points = Box::new([
            x,
            y,
            x + dx * 0.35 + bend_x,
            y + dy * 0.35 + bend_y,
            x + dx * 0.7 + bend_x * 0.8,
            y + dy * 0.7 + bend_y * 0.8,
            end_x,
            end_y,
        ]);
        paths.push(PathStrip { kind: 0, points, is_extra: true });
    }
    (lots, paths)
}
