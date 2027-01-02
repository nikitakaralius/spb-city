use super::Moment;
use super::drops::{Burst, Drop, Drops};
use crate::water::{PierWake, ShipWakes, WaterViewer};
use shared::city::tile_index_at;
use shared::js;
use shared::math::length2;
use shared::random::Random;

/// Что прибой знает о домах.
pub trait FloodedCity {
    /// Стены домов плитки: концы отрезков.
    fn walls_of(&self, tile: usize) -> Vec<[f64; 4]>;

    fn is_inside_building(&self, x: f64, y: f64) -> bool;

    /// Пройдёт ли здесь катер: там же плывёт и мусор.
    fn is_navigable(&self, x: f64, y: f64) -> bool;
}

/// Стена рядом с игроком.
#[derive(Clone, Copy, Debug)]
struct Wall {
    from: [f64; 2],
    to: [f64; 2],
    length: f64,
    /// к игроку
    normal: [f64; 2],
    distance: f64,
}

/// Прибой: волны наводнения о стены домов и течение об опоры мостов.
#[derive(Debug, Default)]
pub(super) struct Surf {
    walls: Vec<Wall>,
    timer: f64,
}

impl Wall {
    fn new([ax, ay, bx, by]: [f64; 4], city: &dyn FloodedCity, viewer: &WaterViewer) -> Option<Self> {
        let length = length2(bx - ax, by - ay);
        if length < 1.5 {
            return None;
        }
        let along = ((viewer.x - ax) * (bx - ax) + (viewer.y - ay) * (by - ay)) / length / length;
        let along = js::clamp(along, 0.0, 1.0);
        let (off_x, off_y) = (ax + (bx - ax) * along - viewer.x, ay + (by - ay) * along - viewer.y);
        let distance = length2(off_x, off_y);
        if distance > 55.0 {
            return None;
        }
        let mut normal = [(by - ay) / length, -(bx - ax) / length];
        if normal[0] * off_x + normal[1] * off_y > 0.0 {
            normal = normal.map(|part| -part);
        }
        let is_inner = city.is_inside_building((ax + bx) / 2.0 + normal[0] * 0.8, (ay + by) / 2.0 + normal[1] * 0.8);
        (!is_inner).then_some(Self { from: [ax, ay], to: [bx, by], length, normal, distance })
    }
}

fn pick(count: usize, random: &mut dyn Random) -> usize {
    (random.unit() * count as f64) as usize
}

impl Surf {
    /// Запоминает шестнадцать ближних стен.
    pub fn find_walls(&mut self, &Moment { city, viewer, .. }: &Moment) {
        let mut tiles: Vec<usize> = Vec::new();
        for (right, up) in [(-45.0, -45.0), (-45.0, 45.0), (45.0, -45.0), (45.0, 45.0)] {
            tiles.extend(tile_index_at(viewer.x + right, viewer.y + up).filter(|tile| !tiles.contains(tile)));
        }
        let walls = tiles.iter().flat_map(|&tile| city.walls_of(tile));
        self.walls = walls.filter_map(|ends| Wall::new(ends, city, viewer)).collect();
        self.walls.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        self.walls.truncate(16);
    }

    pub fn splash_walls(&mut self, now: &Moment, drops: &mut Drops, wakes: &mut ShipWakes, random: &mut dyn Random) {
        let &Moment { dt, level, sea, viewer, .. } = now;
        self.timer -= dt;
        if self.timer >= 0.0 || self.walls.is_empty() {
            return;
        }
        self.timer = 0.09;
        for _ in 0..24 {
            let wall = self.walls[pick(self.walls.len(), random)];
            if random.unit() * 20.0 > wall.length {
                continue;
            }
            let t = random.unit();
            let (x, y) = (wall.from[0] + (wall.to[0] - wall.from[0]) * t, wall.from[1] + (wall.to[1] - wall.from[1]) * t);
            let (dx, dy) = (x - viewer.x, y - viewer.y);
            let distance = length2(dx, dy);
            if distance > 60.0 || dx * js::sin(viewer.yaw) + dy * js::cos(viewer.yaw) < distance * 0.4 {
                continue;
            }
            let wave = sea.height(x, y);
            let [nx, ny] = wall.normal;
            if wave < 0.04 {
                continue;
            }
            let power = js::min(3.0, 1.3 + wave * 4.0);
            for i in 0..4 {
                let spread = (f64::from(i) - 1.5) * 0.8;
                let burst = Burst {
                    place: [x + nx * 0.25 - ny * spread, y + ny * 0.25 + nx * spread],
                    height: level + wave,
                    power: power * (0.5 + random.unit() * 0.6),
                    push: [nx * 0.7, ny * 0.7],
                };
                drops.burst(&burst, random);
            }
            wakes.splash(x + nx, y + ny, power * 0.8, sea.time());
            break;
        }
    }

    fn splash_pier(level: f64, viewer: &WaterViewer, piers: &[PierWake], drops: &mut Drops, random: &mut dyn Random) {
        let distance_to = |pier: &PierWake| length2(pier.start[0] - viewer.x, pier.start[1] - viewer.y);
        let mut nearest = piers[pick(piers.len(), random)];
        for _ in 1..4 {
            let candidate = piers[pick(piers.len(), random)];
            if distance_to(&candidate) < distance_to(&nearest) {
                nearest = candidate;
            }
        }
        if distance_to(&nearest) >= 130.0 || viewer.eye_height >= 50.0 {
            return;
        }
        let PierWake { start: [x, y], direction: [dx, dy], half_width } = nearest;
        let offset = (random.unit() * 2.0 - 1.0) * half_width;
        let share = offset.abs() / half_width;
        for i in 0..9 {
            drops.add(&Drop {
                place: [x - dy * offset - dx * 0.5, y + dx * offset - dy * 0.5],
                height: level + 0.1,
                velocity: [-dx * (0.8 - share) - dy * offset / half_width * 2.4, -dy * (0.8 - share) + dx * offset / half_width * 2.4],
                rise: 1.6 + random.unit() * 3.4,
                size: if i % 3 == 0 { 0.5 + random.unit() * 0.7 } else { 0.05 + random.unit() * 0.1 },
            });
        }
    }

    /// winter: зимой вода подо льдом и не бурлит.
    pub fn splash_piers(&mut self, now: &Moment, winter: f64, piers: &[PierWake], drops: &mut Drops, random: &mut dyn Random) {
        let &Moment { dt, level, sea, viewer, .. } = now;
        if sea.wave_strength <= 0.3 || winter >= 0.5 {
            return;
        }
        self.timer -= dt;
        if self.timer < 0.0 && !piers.is_empty() {
            self.timer = 0.04;
            Self::splash_pier(level, viewer, piers, drops, random);
        }
    }
}
