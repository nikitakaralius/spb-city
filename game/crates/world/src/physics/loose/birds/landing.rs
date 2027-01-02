//! Где птицам сесть: карнизы домов, парапеты, открытая земля.

use shared::js;
use shared::math::{clamp, clamp01};
use shared::random::Random;

use super::{Flock, Species};
use crate::physics::loose::street::{EmbankmentWall, StreetFrame};
use crate::physics::loose::survey::is_on_road;

/// Карниз или парапет, на котором сидят в ряд.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ledge {
    pub start: [f64; 2],
    pub direction: [f64; 2],
    pub length: f64,
    pub height: f64,
    pub outward: [f64; 2],
}

/// Ближайший к точке парапет длиннее шести метров, не дальше семидесяти.
fn nearest_parapet(walls: &[EmbankmentWall], [x, y]: [f64; 2]) -> Option<&EmbankmentWall> {
    let mut best = None;
    let mut best_distance = 4900.0;
    for wall in walls {
        let [ax, ay] = wall.from;
        let (dx, dy) = (wall.to[0] - ax, wall.to[1] - ay);
        let t = clamp01(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy + 1e-9));
        let (off_x, off_y) = (ax + dx * t - x, ay + dy * t - y);
        let distance = off_x * off_x + off_y * off_y;
        if distance < best_distance && dx.abs() + dy.abs() > 6.0 {
            best_distance = distance;
            best = Some(wall);
        }
    }
    best
}

/// Лучший карниз и его счёт: меньше лучше.
struct Search<'a, 'b> {
    frame: &'a StreetFrame<'b>,
    from: [f64; 2],
    reach: f64,
    best: Option<(f64, Ledge)>,
}

impl Search<'_, '_> {
    fn check(&mut self, building: usize, random: &mut dyn Random) {
        let buildings = self.frame.street.buildings();
        let height = f64::from(buildings.height_quarters[building]) / 4.0;
        if buildings.base_height_quarters[building] > 1 || !(5.0..=27.0).contains(&height) || buildings.flags[building] & 1 == 1 {
            return;
        }
        let outline = buildings.outline_of(building);
        let ([x, y], [first_x, first_y]) = (self.from, buildings.point(outline.start));
        if (first_x - x).abs() > 90.0 || (first_y - y).abs() > 90.0 {
            return;
        }
        for index in outline.clone() {
            let [ax, ay] = buildings.point(index);
            let [bx, by] = buildings.point(if index + 1 < outline.end { index + 1 } else { outline.start });
            let (dx, dy) = (bx - ax, by - ay);
            let length = (dx * dx + dy * dy).sqrt();
            if length < 11.0 {
                continue;
            }
            let middle = [ax + dx / 2.0, ay + dy / 2.0];
            let (off_x, off_y) = (middle[0] - x, middle[1] - y);
            let distance = (off_x * off_x + off_y * off_y).sqrt();
            let outward = [dy / length, -dx / length];
            let player = &self.frame.player;
            if distance > self.reach || (player.x - middle[0]) * outward[0] + (player.y - middle[1]) * outward[1] < 3.0 {
                continue;
            }
            let score = distance + random.unit() * 25.0;
            if self.best.as_ref().is_none_or(|(best, _)| score < *best)
                && !self.frame.street.is_inside_building(middle[0] + outward[0] * 1.2, middle[1] + outward[1] * 1.2)
            {
                let direction = [dx / length, dy / length];
                let start = [ax + direction[0] * 0.8, ay + direction[1] * 0.8];
                self.best = Some((score, Ledge { start, direction, length: length - 1.6, height: height + 0.12, outward }));
            }
        }
    }
}

fn find_ledge(from: [f64; 2], reach: f64, frame: &StreetFrame, random: &mut dyn Random) -> Option<Ledge> {
    let [x, y] = from;
    let own = frame.street.tile_of(x, y);
    let mut search = Search { frame, from, reach, best: None };
    for j in -1..2 {
        for i in -1..2 {
            let tile = frame.street.tile_of(x + f64::from(i) * 45.0, y + f64::from(j) * 45.0);
            if (i != 0 || j != 0) && tile == own {
                continue;
            }
            for building in frame.street.buildings().in_tile(tile) {
                search.check(building, random);
            }
        }
    }
    search.best.map(|(_, ledge)| ledge)
}

fn is_open_ground(x: f64, y: f64, frame: &StreetFrame) -> bool {
    let street = frame.street;
    street.ground(x, y, 1.0).is_some() && !street.is_water(x, y) && !is_on_road(x, y, street) && !street.is_inside_building(x, y)
}

impl Flock {
    /// Чайки садятся в ряд на парапет недалеко от точки.
    fn land_on_parapet(&mut self, at: [f64; 2], frame: &StreetFrame, random: &mut dyn Random) -> bool {
        let Some(wall) = nearest_parapet(frame.street.parapets(frame.street.tile_of(at[0], at[1])), at) else { return false };
        let ([ax, ay], player) = (wall.from, &frame.player);
        let (dx, dy) = (wall.to[0] - ax, wall.to[1] - ay);
        let length = (dx * dx + dy * dy).sqrt();
        let side = if random.unit() < 0.5 { 14.0 } else { -14.0 };
        let along = clamp(((player.x - ax) * dx + (player.y - ay) * dy) / length + side, 4.0, js::max(4.0, length - 4.0));
        let half = js::min(length, 8.0) / 2.0;
        let direction = [dx / length, dy / length];
        self.at = [ax + direction[0] * along, ay + direction[1] * along];
        self.ledge_offset = clamp(along - half, 0.0, length - 2.0 * half);
        let edge = |from: f64, outward: f64| from - (outward * wall.thickness) / 2.0;
        self.ledge = Some(Ledge {
            start: [edge(ax, wall.outward[0]), edge(ay, wall.outward[1])],
            direction,
            length,
            height: wall.top + 0.02,
            outward: wall.outward,
        });
        true
    }

    /// Ищет место перед игроком на этом расстоянии от него.
    pub(super) fn find_place(&mut self, [nearest, farthest]: [f64; 2], frame: &StreetFrame, random: &mut dyn Random) -> bool {
        let player = &frame.player;
        for attempt in 0..14 {
            let heading = player.yaw + (random.unit() - 0.5) * if attempt < 8 { 1.7 } else { 6.0 };
            let distance = nearest + random.unit() * (farthest - nearest);
            let (x, y) = (player.x + js::sin(heading) * distance, player.y + js::cos(heading) * distance);
            if self.species == Species::Gull {
                return self.land_on_parapet([x, y], frame, random);
            }
            let clear = if attempt < 10 { 5.0 } else { 2.2 };
            let around = [[x, y], [x + clear, y], [x - clear, y], [x, y + clear], [x, y - clear]];
            if around.iter().all(|&[x, y]| is_open_ground(x, y, frame)) {
                self.at = [x, y];
                return true;
            }
        }
        false
    }

    /// Куда садиться после испуга: чайкам парапет, голубям карниз или снова земля.
    pub(super) fn choose_destination(&mut self, frame: &StreetFrame, random: &mut dyn Random) {
        if self.species == Species::Gull {
            self.find_place([18.0, 60.0], frame, random);
            return;
        }
        let wants_ledge = !self.is_perched && random.unit() < 0.65;
        let ledge = if wants_ledge { find_ledge(self.at, 60.0, frame, random) } else { None };
        self.is_perched = ledge.is_some();
        if ledge.is_some() {
            self.ledge = ledge;
        } else {
            self.find_place([14.0, 40.0], frame, random);
        }
    }
}
