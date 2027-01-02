//! Что убрать с проезжей части: заборы, мусорки, скамейки и деревья, которые карта поставила на полосу.

use std::collections::HashMap;

use crate::city::Road;
use crate::js::{atan2, cos, hypot, max, min, sin};

/// Выше этого от земли машинам ничего не мешает.
const GROUND_LIMIT: f64 = 0.6;

/// Проезжая часть отрезка дороги.
#[derive(Clone, Copy, Debug)]
struct LaneBox {
    u: f64,
    v: f64,
    half: f64,
    width: f64,
    x: f64,
    y: f64,
    /// Охват по осям.
    reach: [f64; 2],
    road_width: f64,
    name_index: usize,
    is_one_way: bool,
}

/// Прямоугольник на земле: середина, угол, полудлина и полуширина.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub along: f64,
    pub across: f64,
}

impl Footprint {
    pub fn point(x: f64, y: f64) -> Self {
        Self { x, y, angle: 0.0, along: 0.0, across: 0.0 }
    }
}

/// Проезжая часть всех дорог плитки.
#[derive(Clone, Debug, Default)]
pub struct Corridor {
    boxes: Vec<LaneBox>,
}

impl Corridor {
    pub fn new<'a>(roads: impl IntoIterator<Item = &'a Road>) -> Self {
        let mut boxes = vec![];
        for road in roads {
            let is_closed = road.rules.as_ref().is_some_and(|rules| !rules.allows_forward && !rules.allows_backward);
            if road.class > 5 || road.track_lift != 0.0 || is_closed {
                continue;
            }
            for i in 1..road.point_count() {
                let (from, to) = (road.point(i - 1), road.point(i));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let length = hypot(&[dx, dy]);
                let (a, b) = (road.height(i - 1), road.height(i));
                if length < 0.05 || min(a, b) > GROUND_LIMIT {
                    continue;
                }
                // въезд на мост обрезается там, где поднимается над землёй
                let cut = (GROUND_LIMIT - a) / (b - a);
                let low = if a > GROUND_LIMIT { cut } else { 0.0 };
                let high = if b > GROUND_LIMIT { cut } else { 1.0 };
                let (u, v, half) = (dx / length, dy / length, length * (high - low) / 2.0);
                let width = road.width / 2.0 - 0.45;
                if half <= 0.0 || width <= 0.0 {
                    continue;
                }
                boxes.push(LaneBox {
                    u,
                    v,
                    half,
                    width,
                    x: from[0] + dx * (low + high) / 2.0,
                    y: from[1] + dy * (low + high) / 2.0,
                    reach: [u.abs() * half + v.abs() * width, v.abs() * half + u.abs() * width],
                    road_width: road.width,
                    name_index: road.name_index,
                    is_one_way: road.is_one_way,
                });
            }
        }
        Self { boxes }
    }

    /// Стоит ли предмет на проезжей части.
    pub fn overlaps(&self, footprint: Footprint) -> bool {
        let Footprint { x, y, angle, along, across } = footprint;
        let (c, d, reach) = (cos(angle), sin(angle), along + across);
        self.boxes.iter().any(|lane| {
            let (dx, dy) = (x - lane.x, y - lane.y);
            if dx.abs() > lane.reach[0] + reach || dy.abs() > lane.reach[1] + reach {
                return false;
            }
            let (cos, sin) = ((c * lane.u + d * lane.v).abs(), (c * lane.v - d * lane.u).abs());
            let side = dy * lane.u - dx * lane.v;
            if side.abs() >= lane.width + along * sin + across * cos
                || (dx * lane.u + dy * lane.v).abs() > lane.half + along * cos + across * sin
            {
                return false;
            }
            reach == 0.0
                || ((dx * c + dy * d).abs() <= along + lane.half * cos + lane.width * sin
                    && (dy * c - dx * d).abs() <= across + lane.half * sin + lane.width * cos)
        })
    }

    /// Возвращает вершину забора на разделительную полосу, если она вылезла на полосу движения. `direction`: вдоль забора.
    fn back_to_median(&self, [x, y]: [f64; 2], [dx, dy]: [f64; 2]) -> [f64; 2] {
        let length = hypot(&[dx, dy]);
        if length == 0.0 {
            return [x, y];
        }
        for lane in &self.boxes {
            if !lane.is_one_way || lane.name_index == 0 || (dx * lane.u + dy * lane.v).abs() < 0.95 * length {
                continue;
            }
            let side = (y - lane.y) * lane.u - (x - lane.x) * lane.v;
            if side < lane.road_width / 4.0 || side >= lane.width || ((x - lane.x) * lane.u + (y - lane.y) * lane.v).abs() > lane.half {
                continue;
            }
            let shift = lane.road_width / 2.0 - side + 0.2;
            if shift > 2.2 {
                continue;
            }
            let has_median = self.boxes.iter().any(|other| {
                if !other.is_one_way || other.name_index != lane.name_index || other.u * lane.u + other.v * lane.v > -0.95 {
                    return false;
                }
                let (a, b) = (x - other.x, y - other.y);
                if (a * other.u + b * other.v).abs() > other.half + 0.5 {
                    return false;
                }
                let gap = side + b * other.u - a * other.v - (lane.road_width + other.road_width) / 2.0;
                gap > 0.5 && gap < 18.0
            });
            if has_median {
                return [x - shift * lane.v, y + shift * lane.u];
            }
        }
        [x, y]
    }

    /// Достаёт ли до полосы охват новых вершин предмета. По четыре числа на вершину, в сантиметрах от середины плитки;
    /// `origin`: угол плитки. Если нет, подробно проверять предмет незачем.
    pub fn is_near(&self, vertices: &[i16], [east, north]: [f64; 2]) -> bool {
        let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for vertex in vertices.as_chunks::<4>().0 {
            for (axis, v) in [f64::from(vertex[0]), -f64::from(vertex[2])].into_iter().enumerate() {
                low[axis] = min(low[axis], v);
                high[axis] = max(high[axis], v);
            }
        }
        !vertices.is_empty()
            && self.overlaps(Footprint {
                x: east + 250.0 + (low[0] + high[0]) / 200.0,
                y: north + 250.0 + (low[1] + high[1]) / 200.0,
                angle: 0.0,
                along: (high[0] - low[0]) / 200.0 + 0.1,
                across: (high[1] - low[1]) / 200.0 + 0.1,
            })
    }

    /// Стоит ли предмет на полосе по клеткам столкновений: сетка 2600 в ряд по 20 сантиметров с полем 10 метров, младший бит зимний.
    pub fn covers_cell(&self, mut cells: impl Iterator<Item = u32>, [east, north]: [f64; 2]) -> bool {
        cells.any(|cell| {
            let i = cell >> 1;
            let (column, row) = (f64::from(i % 2600), f64::from(i / 2600));
            self.overlaps(Footprint::point(east - 10.0 + (column + 0.5) * 0.2, north + 510.0 - (row + 0.5) * 0.2))
        })
    }

    /// Лежит ли на полосе мелочь россыпью. Ткань и растяжки над дорогой (виды 11 и 12) не мешают.
    pub fn blocks_loose(&self, kind: u32, x: f64, y: f64) -> bool {
        matches!(kind, 0..=4 | 6 | 7 | 13) && self.overlaps(Footprint::point(x, y))
    }

    /// Стоит ли на полосе остановка или скамейка с урной у края.
    pub fn blocks_furniture(&self, furniture: Furniture, [x, y]: [f64; 2], height: f64, angle: f64) -> bool {
        let [offset, along, across] = match furniture {
            Furniture::Stop => [0.5, 2.45, 0.68],
            Furniture::Bench => [0.43, 1.39, 0.3],
        };
        height < GROUND_LIMIT && self.overlaps(Footprint { x: x + offset * cos(angle), y: y + offset * sin(angle), angle, along, across })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Furniture {
    Stop,
    Bench,
}

/// Мелкие предметы двора и тротуара, которые снимаются целиком, если задели полосу.
pub const SMALL_PROPS: [&str; 13] =
    ["bins", "chain", "bikes", "roadworks", "kiosk", "cafe", "wash", "rug", "tyres", "bed", "domino", "shells", "booth"];

/// Забор: вид, высота, ломаная.
#[derive(Clone, Debug, PartialEq)]
pub struct Fence {
    pub style: u32,
    pub height: f64,
    pub points: Vec<[f64; 2]>,
}

/// Проезжая часть плиток, которые уже понадобились.
struct TileCorridors<TileAt, CorridorOf> {
    tile_at: TileAt,
    corridor_of: CorridorOf,
    known: HashMap<Option<usize>, Corridor>,
}

impl<TileAt: Fn(f64, f64) -> Option<usize>, CorridorOf: FnMut(usize) -> Corridor> TileCorridors<TileAt, CorridorOf> {
    fn at(&mut self, x: f64, y: f64) -> &Corridor {
        let tile = (self.tile_at)(x, y);
        self.known.entry(tile).or_insert_with(|| tile.map_or_else(Corridor::default, &mut self.corridor_of))
    }
}

/// Снимает низкие заборы с проезжей части, остальное оставляет.
/// `tile_at`: номер плитки по месту, `corridor_of`: её проезжая часть.
pub fn clear_fences(
    fences: &[Fence],
    tile_at: impl Fn(f64, f64) -> Option<usize>,
    corridor_of: impl FnMut(usize) -> Corridor,
) -> Vec<Fence> {
    let mut corridors = TileCorridors { tile_at, corridor_of, known: HashMap::new() };
    let mut clean = vec![];
    for fence in fences {
        if fence.style != 1 || fence.height > 1.0 {
            clean.push(fence.clone());
            continue;
        }
        let original = &fence.points;
        let moved = |(i, &[x, y]): (usize, &[f64; 2])| {
            let (a, b) = (original[i.saturating_sub(1)], original[(i + 1).min(original.len() - 1)]);
            corridors.at(x, y).back_to_median([x, y], [b[0] - a[0], b[1] - a[1]])
        };
        let points: Vec<[f64; 2]> = original.iter().enumerate().map(moved).collect();

        let mut parts: Vec<Vec<[f64; 2]>> = vec![];
        let (mut is_open, mut is_cut) = (false, false);
        for pair in points.windows(2) {
            let ([x, y], [dx, dy]) = (pair[0], [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]]);
            let (angle, length) = (atan2(dy, dx), hypot(&[dx, dy]));
            // пролёт бывает почти 300 метров и проходит через плитки, проверяется по полметра
            let steps = (length / 0.5).ceil();
            for k in 0..steps as u32 {
                let k = f64::from(k);
                let f = (k + 0.5) / steps;
                let (a, b) = (x + dx * f, y + dy * f);
                let joint = [x + dx * k / steps, y + dy * k / steps];
                if corridors.at(a, b).overlaps(Footprint { x: a, y: b, angle, along: length / (2.0 * steps), across: 0.0 }) {
                    if is_open && k > 0.0 {
                        parts.last_mut().into_iter().for_each(|part| part.push(joint));
                    }
                    is_open = false;
                    is_cut = true;
                } else if !is_open {
                    parts.push(vec![joint]);
                    is_open = true;
                }
            }
            if is_open {
                parts.last_mut().into_iter().for_each(|part| part.push(pair[1]));
            }
        }
        for points in parts {
            // после разреза не остаётся одинокого столбика
            let length = points.windows(2).fold(0.0, |sum, pair| sum + hypot(&[pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]]));
            if !is_cut || length >= 2.0 {
                clean.push(Fence { points, ..*fence });
            }
        }
    }
    clean
}
