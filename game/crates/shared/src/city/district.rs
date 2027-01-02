//! Районы из сжатых строк: участки домов, линии электропередачи, стройки, вагоны метро и рельсы.

use std::f64::consts::PI;

use super::letters::decode_base64;
use super::pack::{BadPack, unzigzag};
use crate::js::{self, cos, sin};
use crate::math::length2;

/// Участок: прямоугольник вокруг контура, длинная сторона вдоль `angle`.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    pub length: f64,
    pub width: f64,
    pub angle: f64,
    pub outline: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PowerLine {
    pub is_high_voltage: bool,
    pub path: Vec<[f64; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstructionSite {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    /// Два числа из данных, смысл даёт тот, кто строит площадку.
    pub numbers: [u64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MetroCar {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct District {
    pub lots: Vec<Lot>,
    pub power_lines: Vec<PowerLine>,
    pub construction_sites: Vec<ConstructionSite>,
    pub metro_cars: Vec<MetroCar>,
    pub rail_lines: Vec<Vec<[f64; 2]>>,
}

struct Reader {
    bytes: std::vec::IntoIter<u8>,
}

impl Reader {
    fn unsigned(&mut self) -> Result<u64, BadPack> {
        let (mut value, mut shift) = (0u64, 0);
        loop {
            let byte = self.bytes.next().filter(|_| shift < 63).ok_or_else(|| BadPack("район обрывается".to_owned()))?;
            value |= u64::from(byte & 127) << shift;
            shift += 7;
            if byte < 128 {
                return Ok(value);
            }
        }
    }

    fn number(&mut self) -> Result<f64, BadPack> {
        Ok(self.unsigned()? as f64)
    }

    /// Сдвигает точку на следующую пару чисел.
    fn step(&mut self, point: &mut [f64; 2]) -> Result<[f64; 2], BadPack> {
        for axis in point.iter_mut() {
            *axis += unzigzag(self.unsigned()?) as f64;
        }
        Ok(*point)
    }

    fn path(&mut self, count: u64, point: &mut [f64; 2]) -> Result<Vec<[f64; 2]>, BadPack> {
        (0..count).map(|_| self.step(point)).collect()
    }

    fn lot(&mut self, point: &mut [f64; 2]) -> Result<Lot, BadPack> {
        let header = self.unsigned()?;
        let kind = (header & 3) as u8;
        let start = self.step(point)?;
        if header >> 2 == 0 {
            let (length, width) = (self.number()? / 2.0, self.number()? / 2.0);
            return Ok(box_lot(kind, start, [length, width], (self.number()? / 256.0) * PI));
        }
        let mut outline = vec![start];
        outline.extend(self.path((header >> 2) - 1, &mut start.clone())?);
        Ok(outlined_lot(kind, outline))
    }
}

fn box_lot(kind: u8, [x, y]: [f64; 2], [length, width]: [f64; 2], angle: f64) -> Lot {
    let (c, s) = (cos(angle), sin(angle));
    let corner = |[sign_x, sign_y]: [f64; 2]| {
        [x + (c * sign_x * length) / 2.0 - (s * sign_y * width) / 2.0, y + (s * sign_x * length) / 2.0 + (c * sign_y * width) / 2.0]
    };
    let outline = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(corner).to_vec();
    Lot { kind, x, y, length, width, angle, outline }
}

/// Прямоугольник строится вдоль самой длинной стороны.
fn outlined_lot(kind: u8, outline: Vec<[f64; 2]>) -> Lot {
    let (mut longest, mut angle) = (0.0, 0.0);
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let edge = length2(dx, dy);
        if edge > longest {
            longest = edge;
            angle = js::atan2(dy, dx);
        }
    }
    let (c, s) = (cos(angle), sin(angle));
    let (mut low, mut high) = ([1e9; 2], [-1e9; 2]);
    for &[x, y] in &outline {
        for (axis, v) in [x * c + y * s, y * c - x * s].into_iter().enumerate() {
            low[axis] = js::min(low[axis], v);
            high[axis] = js::max(high[axis], v);
        }
    }
    let [u, v] = [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0];
    Lot { kind, x: u * c - v * s, y: u * s + v * c, length: high[0] - low[0], width: high[1] - low[1], angle, outline }
}

impl District {
    /// Читает район из строки base64.
    pub fn decode(encoded: &str) -> Result<Self, BadPack> {
        let mut reader = Reader { bytes: decode_base64(encoded).into_iter() };
        let mut district = Self::default();
        let mut point = [0.0; 2];
        for _ in 0..reader.unsigned()? {
            district.lots.push(reader.lot(&mut point)?);
        }
        point = [0.0; 2];
        for _ in 0..reader.unsigned()? {
            let header = reader.unsigned()?;
            district.power_lines.push(PowerLine { is_high_voltage: header & 1 != 0, path: reader.path(header >> 1, &mut point)? });
        }
        point = [0.0; 2];
        for _ in 0..reader.unsigned()? {
            let [x, y] = reader.step(&mut point)?;
            let angle = (reader.number()? / 256.0) * PI;
            district.construction_sites.push(ConstructionSite { x, y, angle, numbers: [reader.unsigned()?, reader.unsigned()?] });
        }
        point = [0.0; 2];
        for _ in 0..reader.unsigned()? {
            let [x, y] = reader.step(&mut point)?;
            district.metro_cars.push(MetroCar { x: x / 4.0, y: y / 4.0, angle: (reader.number()? / 4096.0) * PI });
        }
        point = [0.0; 2];
        for _ in 0..reader.unsigned()? {
            let count = reader.unsigned()?;
            let path = reader.path(count, &mut point)?;
            district.rail_lines.push(path.into_iter().map(|[x, y]| [x / 2.0, y / 2.0]).collect());
        }
        Ok(district)
    }
}

/// Вагон на запасных путях: место, поворот в градусах, какие у него концы (1 или 3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowSection {
    pub x: f64,
    pub y: f64,
    pub degrees: f64,
    pub flags: u8,
}

pub fn row_section_placements() -> impl Iterator<Item = RowSection> {
    let angle = (71.34 * PI) / 180.0;
    [(-11.8, 8.0, 8), (42.3, -14.0, 6)].into_iter().flat_map(move |(side, start, count)| {
        (0..count).map(move |i| {
            let along = start + f64::from(i) * 20.6;
            RowSection {
                x: 7034.0 + along * cos(angle) + side * sin(angle),
                y: 12317.0 + along * sin(angle) - side * cos(angle),
                degrees: if i != 0 { 71.34 } else { -108.66 },
                flags: if i != 0 && i < count - 1 { 1 } else { 3 },
            }
        })
    })
}
