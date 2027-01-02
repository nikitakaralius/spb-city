//! Куда падает свет вокруг игрока: фонари, витрины, вывески, памятники, мосты.

use shared::js;
use shared::math::{Vec2, Vec4, clamp, length2};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Половина стороны карты света в метрах.
pub const LAMP_MAP_REACH: f64 = 512.;
/// Столько фонарей рядом с игроком помнит игра.
pub const NEAR_LAMPS: usize = 3000;
/// Стольким фонарям видна дорожка на мокрой земле.
pub const WET_LAMPS: usize = 10;

/// Вид пятна: его знает шейдер карты.
const WALL_GLOW: f64 = -8.;
const BEAM: f64 = -9.;

/// Полный оборот, как его округляют плитки: от этого числа зависит, где кончается луч.
const FULL_TURN: f64 = 6.28318;

/// Плитка города с её фонарями: по пять чисел, x, высота, z, поворот, вид.
#[derive(Clone, Copy, Debug)]
pub struct LampTile<'a> {
    pub origin: [f64; 2],
    pub lamps: &'a [f32],
}

/// Огонёк уличной сцены: место и яркость.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub place: [f64; 2],
    pub brightness: f64,
}

/// Разводной мост с фонарями по краям: длина и место в мире по пути вдоль и поперёк.
pub struct LampBridge<'a> {
    pub length: f64,
    pub place: &'a dyn Fn(f64, f64) -> [f64; 2],
}

/// Всё, что светит вокруг.
#[derive(Default)]
pub struct LampSources<'a> {
    pub tiles: Vec<LampTile<'a>>,
    /// огни на стенах каждой плитки: по семь чисел, x, y, нормаль, высота, ширина, вид
    pub facades: Vec<&'a [f32]>,
    /// контуры памятников: отрезки
    pub outlines: Vec<[f64; 4]>,
    pub bridge: Option<LampBridge<'a>>,
    /// новогодние гирлянды
    pub garlands: &'a [[f64; 2]],
    pub glows: Vec<Glow>,
}

/// Пятна света вокруг игрока и ближние фонари.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LampPoints {
    /// место на карте от -1 до 1 и вид
    pub spots: Vec<f32>,
    /// размер пятна и поворот одним числом, у обычных ноль
    pub sizes: Vec<f32>,
    /// ближние фонари: x, y, высота лампы, дорожный ли, высота земли
    pub lamps: Vec<f32>,
    /// вывески: те же семь чисел
    pub signs: Vec<[f32; 7]>,
}

/// Фонари на набережной у Кунсткамеры: в данных города их нет.
static QUAY_LAMPS: LazyLock<Vec<[f64; 2]>> = LazyLock::new(|| {
    let walls = [[-1524., -1136.6, -1415.4, -1187.4], [-1415.4, -1187.4, -1387.4, -1196.6], [-1387.4, -1196.6, -1264.8, -1215.4]];
    let hang = |[x0, y0, x1, y1]: [f64; 4]| {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let length = length2(dx, dy);
        let count = js::round(length / 9.);
        (0..count as u32).map(move |i| {
            let at = f64::from(i) + 0.5;
            [x0 + dx * at / count + dy / length * 8., y0 + dy * at / count - dx / length * 8.]
        })
    };
    walls.into_iter().flat_map(hang).collect()
});

struct Painter {
    eye: [f64; 2],
    spots: Vec<[f64; 3]>,
    sizes: Vec<f64>,
    /// дальние концы лучей: их рисуют последними
    beams: Vec<[f64; 2]>,
    lamps: Vec<f32>,
    signs: Vec<[f32; 7]>,
}

impl Painter {
    fn on_map(&self, x: f64, y: f64) -> [f64; 2] {
        [(x - self.eye[0]) / LAMP_MAP_REACH, (self.eye[1] - y) / LAMP_MAP_REACH]
    }

    fn add(&mut self, [x, y]: [f64; 2], kind: f64, size: f64) {
        self.spots.push([x, y, kind]);
        self.sizes.push(size);
    }

    fn add_tile(&mut self, tile: &LampTile) {
        let [origin_x, origin_y] = tile.origin;
        if (origin_x + 250. - self.eye[0]).abs() > 800. || (origin_y + 250. - self.eye[1]).abs() > 800. {
            return;
        }
        for lamp in tile.lamps.as_chunks::<5>().0 {
            let [x, ground, z, turn, kind] = lamp.map(f64::from);
            let is_road = f64::from(u8::from(kind == 1.));
            let (sin, cos) = (js::sin(turn), js::cos(turn));
            let lamp_x = origin_x + x + sin * is_road * 1.7;
            let lamp_y = origin_y - z - cos * is_road * 1.7;
            let map_x = (lamp_x - self.eye[0]) / LAMP_MAP_REACH;
            let map_y = (-lamp_y + self.eye[1]) / LAMP_MAP_REACH;
            if self.lamps.len() < NEAR_LAMPS * 5 && map_x * map_x + map_y * map_y < 0.95 {
                let height = ground + if kind > 0.5 { 8.15 } else { 5.2 };
                self.lamps.extend([lamp_x, lamp_y, height, is_road, ground].map(|number| number as f32));
            }
            if map_x.abs() >= 1.05 || map_y.abs() >= 1.05 {
                continue;
            }
            self.add([map_x, map_y], is_road, 0.);
            // в повороте спрятана и длина луча: сколько в нём лишних оборотов
            let reach = ((turn + 3.15) / FULL_TURN).floor();
            let shift = if reach > 6. { reach * if reach > 13. { 0.3 } else { 0.5 } / LAMP_MAP_REACH } else { 0.02 };
            let end = [map_x + sin * shift, map_y + cos * shift];
            if reach > 6. {
                self.beams.push(end);
            } else if is_road == 0. {
                self.add(end, 2.3, 0.);
            }
        }
    }

    fn add_facades(&mut self, lights: &[f32]) {
        for light in lights.as_chunks::<7>().0 {
            let [x, y, normal_x, normal_y, _, width, kind] = light.map(f64::from);
            let map_x = (x + normal_x * 1.6 - self.eye[0]) / LAMP_MAP_REACH;
            let map_y = (self.eye[1] - y - normal_y * 1.6) / LAMP_MAP_REACH;
            if map_x.abs() > 1. || map_y.abs() > 1. {
                continue;
            }
            let size =
                if kind == 0. { (js::max(2.6, js::min(width, 7.)) * 4.).trunc() * 8. + js::atan2(normal_y, normal_x) + PI } else { 0. };
            let color = match kind {
                ..0. => 7.,
                ..1. => 0.,
                ..2. => 1.,
                _ => 2. + ((kind - 2.) / 5.).trunc(),
            };
            self.add([map_x, map_y], -1. - color, size);
            if kind != 0. && map_x.abs() + map_y.abs() < 0.7 {
                self.signs.push(*light);
            }
        }
    }

    fn add_outline(&mut self, [x0, y0, x1, y1]: [f64; 4]) {
        let length = length2(x1 - x0, y1 - y0);
        let is_far = (x0 - self.eye[0]).abs() > 520. || (y0 - self.eye[1]).abs() > 520.;
        if length < 4. || self.spots.len() > 8000 || is_far {
            return;
        }
        let pieces = (length / 9.).ceil();
        for piece in 0..pieces as u32 {
            let t = (f64::from(piece) + 0.5) / pieces;
            let map_x = (x0 + (x1 - x0) * t - self.eye[0]) / LAMP_MAP_REACH;
            let map_y = (self.eye[1] - y0 - (y1 - y0) * t) / LAMP_MAP_REACH;
            self.add([map_x, map_y], WALL_GLOW, 0.);
        }
    }

    /// Огонёк сцены виден там, где рядом нет фонаря.
    fn add_glow(&mut self, glow: &Glow) {
        let [x, y] = self.on_map(glow.place[0], glow.place[1]);
        if glow.brightness == 0. || x.abs() > 1. || y.abs() > 1. {
            return;
        }
        let lamps = self.spots.iter().filter(|spot| spot[2] < 2.);
        let nearest = lamps.fold(1e9, |nearest, spot| js::min(nearest, length2(spot[0] - x, spot[1] - y) * LAMP_MAP_REACH));
        let light = 0.75 * glow.brightness * clamp((nearest - 5.) / 9., 0., 1.);
        if light > 0.05 {
            self.add([x, y], 2. + light, 0.);
        }
    }
}

impl LampPoints {
    /// Собирает весь свет вокруг этого места.
    pub fn collect(sources: &LampSources, eye: [f64; 2], is_winter: bool) -> Self {
        let mut painter = Painter { eye, spots: Vec::new(), sizes: Vec::new(), beams: Vec::new(), lamps: Vec::new(), signs: Vec::new() };
        sources.tiles.iter().for_each(|tile| painter.add_tile(tile));
        sources.facades.iter().for_each(|lights| painter.add_facades(lights));
        sources.outlines.iter().for_each(|&wall| painter.add_outline(wall));
        if length2(eye[0] + 1400., eye[1] + 1190.) < 600. {
            for &[x, y] in QUAY_LAMPS.iter() {
                painter.add(painter.on_map(x, y), WALL_GLOW, 0.);
            }
        }
        if let Some(bridge) = &sources.bridge {
            let mut along = 4.;
            while along < bridge.length {
                for side in [1., -1.] {
                    let [x, z] = (bridge.place)(along, side * 13.);
                    painter.add([(x - eye[0]) / LAMP_MAP_REACH, (z + eye[1]) / LAMP_MAP_REACH], 0., 0.);
                }
                along += 24.;
            }
        }
        for &[x, y] in sources.garlands {
            if painter.spots.len() < 9000 {
                painter.add(painter.on_map(x, y), WALL_GLOW, 0.);
            }
        }
        sources.glows.iter().for_each(|glow| painter.add_glow(glow));
        for end in std::mem::take(&mut painter.beams) {
            painter.add(end, BEAM, if is_winter { 32. } else { 64. });
        }
        Self {
            spots: painter.spots.iter().flatten().map(|&number| number as f32).collect(),
            sizes: painter.sizes.iter().map(|&size| size as f32).collect(),
            lamps: painter.lamps,
            signs: painter.signs,
        }
    }
}

/// Десять фонарей, чьи дорожки видны на мокрой земле: ближние и те, что впереди.
pub fn wet_lamps(lamps: &[f32], eye: Vec2, yaw: f64) -> [Vec4; WET_LAMPS] {
    let (sin, cos) = (js::sin(yaw), js::cos(yaw));
    let mut found = [(1e9, Vec4::new(100000., 100000., 5., 0.)); WET_LAMPS];
    for lamp in lamps.as_chunks::<5>().0 {
        let [x, y, height, is_road, _] = lamp.map(f64::from);
        let (dx, dy) = (x - eye.x, y - eye.y);
        let distance = length2(dx, dy);
        let score = distance - (cos * dy + sin * dx) * 0.6;
        if distance > 130. || score >= found[WET_LAMPS - 1].0 {
            continue;
        }
        let slot = found.iter().position(|(other, _)| *other > score).unwrap_or(WET_LAMPS - 1);
        found[slot..].rotate_right(1);
        found[slot] = (score, Vec4::new(x, -y, height, if is_road > 0.5 { 0. } else { 1. }));
    }
    found.map(|(_, lamp)| lamp)
}
