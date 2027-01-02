use shared::city::{Road, tile_index_at};
use shared::js::{atan2, max, min, or};
use shared::math::length2;
use world::physics::contacts::{CarOwner, Contacts, Hit, Pressed};
use world::physics::ground::CityGround;
use world::physics::standing::{CarId, ParkedSpot, StandingCars};
use world::traffic::cars::CarTraffic;
use world::traffic::street::NearbyRoads;
use world::traffic::trams::{StreetTram, TramRails};

use super::tiles::CarTiles;
use super::wall_gaps::RoadGaps;
use crate::car::street::{CrashStreet, ParkedPlace, TrafficCar};
use crate::net::track::Push;

/// Ниже этого машина едет по земле, а не по мосту.
const STREET_LEVEL: f64 = 1.0;
/// Выше этого стены домов уже под мостом.
const OVER_HOUSES: f64 = 2.5;
/// На столько оси ниже дороги.
pub(crate) const AXLES: f64 = 0.15;
/// Длиннее этого кусок перил не бывает.
const RAILING_PIECE: f64 = 3.0;
const CAR_REACH: f64 = 2.2;
const TRAM_REACH: f64 = 2.5;

/// Собранные препятствия и стены, уже разрезанные дорогами. Живёт всю игру.
#[derive(Clone, Debug, Default)]
pub struct Obstacles {
    pub(crate) contacts: Contacts,
    gaps: RoadGaps,
}

/// Столбы, которые стоят на картах вручную расставленных мест.
pub trait SceneryPosts {
    /// Столбы ближе `reach`: место и радиус.
    fn visit(&self, x: f64, y: f64, reach: f64, post: &mut dyn FnMut([f64; 2], f64));
}

/// Удары о машины, которые ведут другие игры.
pub trait ForeignBlows {
    fn is_told(&self, own: Option<CarId>, foreign: CarId) -> bool;

    fn tell(&mut self, own: Option<CarId>, foreign: CarId, push: Push);
}

/// Настоящая улица на один шаг.
pub struct CarStreet<'a> {
    pub ground: &'a CityGround,
    pub tiles: &'a mut CarTiles,
    pub obstacles: &'a mut Obstacles,
    pub traffic: &'a mut CarTraffic,
    pub standing: &'a mut StandingCars,
    pub trams: &'a [StreetTram],
    pub rails: &'a TramRails,
    /// Дороги вокруг игрока.
    pub roads: &'a NearbyRoads,
    pub scenery: Option<&'a dyn SceneryPosts>,
    pub is_winter: bool,
    /// Машина игрока, пока он из неё вышел. `PlayerCar` ведёт её сам.
    pub own_parked: Option<CarId>,
    /// Пусто: игра без соседей.
    pub blows: Option<&'a mut dyn ForeignBlows>,
}

/// Столько метров от оси моста до перил.
fn railing_offset(road: &Road) -> f64 {
    let sidewalk = match road.class {
        6 => 0.0,
        _ if road.nevsky_half != 0 => 3.1,
        5 => 0.6,
        _ => 2.2,
    };
    road.width / 2.0 - 0.1 + sidewalk
}

impl CarStreet<'_> {
    /// Высота дороги не выше `max_height`.
    pub fn height(&self, x: f64, y: f64, max_height: f64) -> Option<f64> {
        self.ground.road_height(x, y, max_height)
    }

    pub fn is_on_road(&self, x: f64, y: f64) -> bool {
        self.roads.direction_at(&self.ground.city, x, y).is_some()
    }

    fn gather_walls(&mut self, tile: Option<usize>, corner: [f64; 2], [x, y]: [f64; 2], ground: f64, range: f64) {
        let Obstacles { contacts, gaps } = &mut *self.obstacles;
        for wall in gaps.walls(self.ground, tile, corner) {
            let ([ax, ay], [bx, by]) = (wall.from, wall.to);
            let is_away = (ax < x - range && bx < x - range)
                || (ax > x + range && bx > x + range)
                || (ay < y - range && by < y - range)
                || (ay > y + range && by > y + range);
            if is_away || !wall.blocks_level(ground) || (ground > OVER_HOUSES && wall.top == f64::INFINITY) {
                continue;
            }
            if contacts.are_walls_full() {
                break;
            }
            contacts.add_wall([ax, ay, bx, by]);
        }
    }

    fn gather_cars(&mut self, [x, y]: [f64; 2], ground: f64, range: f64, moving: Option<CarId>) {
        let contacts = &mut self.obstacles.contacts;
        let is_near = |at: [f64; 2], z: f64, reach: f64| {
            (at[0] - x).abs() < reach && (at[1] - y).abs() < reach && (z + AXLES - ground).abs() < CAR_REACH
        };
        for car in self.traffic.cars().iter().filter(|car| is_near([car.x, car.y], car.z, range + 7.0)) {
            let half = [or(car.half_length, 2.2) - 0.05, or(car.half_width, 0.95) - 0.05];
            contacts.add_box([car.x, car.y], car.yaw, half, Hit::Car(Some(CarOwner::Traffic(car.id))));
        }
        for (id, car) in self.standing.iter() {
            let is_own = Some(id) == self.own_parked && moving.is_none();
            if car.is_shown && !is_own && Some(id) != moving && is_near([car.x, car.y], car.z, range + 3.0) {
                contacts.add_box([car.x, car.y], car.yaw, [2.2, 0.95], Hit::Car(Some(CarOwner::Standing(id))));
            }
        }
    }

    fn gather_railings(&mut self, [x, y]: [f64; 2], ground: f64, range: f64) {
        for &index in self.ground.roads_near(x, y, 0).iter() {
            let road = &self.ground.city.roads[index];
            let has_railings = road.is_bridge && !road.has_own_deck && !road.is_extra_deck && (road.class == 6 || road.is_over_water);
            if has_railings {
                for start in 0..road.point_count().saturating_sub(1) {
                    self.gather_railing(road, start, [x, y], ground, range);
                }
            }
        }
    }

    /// Перила вдоль одного прямого участка моста. Там, где сбоку другая дорога, их нет.
    fn gather_railing(&mut self, road: &Road, start: usize, [x, y]: [f64; 2], ground: f64, range: f64) {
        let ([ax, ay], [bx, by]) = (road.point(start), road.point(start + 1));
        let margin = range + 28.0;
        if min(ax, bx) > x + margin || max(ax, bx) < x - margin || min(ay, by) > y + margin || max(ay, by) < y - margin {
            return;
        }
        let (dx, dy) = (bx - ax, by - ay);
        let length = or(length2(dx, dy), 1.0);
        let pieces = (length / RAILING_PIECE).ceil();
        let offset = railing_offset(road);
        let (low, high) = (road.height(start), road.height(start + 1));
        for piece in 0..pieces as usize {
            let t = (piece as f64 + 0.5) / pieces;
            let (middle_x, middle_y) = (ax + dx * t, ay + dy * t);
            let deck = low + (high - low) * t;
            if (deck + AXLES - ground).abs() > 1.2
                || (middle_x - x).abs() > range + offset + 2.0
                || (middle_y - y).abs() > range + offset + 2.0
            {
                continue;
            }
            for side in [-1.0, 1.0] {
                if road.nevsky_half != 0 && side > 0.0 {
                    continue;
                }
                let aside = |offset: f64| [middle_x - (dy / length) * offset * side, middle_y + (dx / length) * offset * side];
                let [behind_x, behind_y] = aside(offset + 0.5);
                if !self.is_on_road(behind_x, behind_y) {
                    let half = [length / pieces / 2.0, 0.06];
                    self.obstacles.contacts.add_box(aside(offset), atan2(dx, dy), half, Hit::Solid);
                }
            }
        }
    }

    fn gather_trams(&mut self, ground: f64) {
        for tram in self.trams {
            let Some(place) = &tram.place else { continue };
            if place.distance < 60.0 && (tram.height.unwrap_or(0.0) + AXLES - ground).abs() < TRAM_REACH {
                for section in &place.sections {
                    self.obstacles.contacts.add_box([section.x, section.y], section.yaw, [7.0, 1.3], Hit::Car(None));
                }
            }
        }
    }

    /// Собирает всё твёрдое вокруг точки. `moving`: битая машина, которую сейчас двигают, пусто: машина игрока.
    pub fn collect(&mut self, [x, y]: [f64; 2], ground: f64, range: f64, moving: Option<CarId>) {
        self.obstacles.contacts.clear();
        let reach = max(range, 40.0);
        let mut visited = Vec::with_capacity(4);
        for [side_x, side_y] in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
            let corner = [x + side_x * reach, y + side_y * reach];
            let tile = tile_index_at(corner[0], corner[1]);
            if visited.contains(&tile) {
                continue;
            }
            visited.push(tile);
            self.gather_walls(tile, corner, [x, y], ground, range);
            if let Some(tile) = tile.filter(|_| ground < STREET_LEVEL) {
                self.tiles.gather(&mut self.obstacles.contacts, tile, [x, y], range, self.is_winter);
            }
        }
        self.gather_cars([x, y], ground, range, moving);
        self.gather_railings([x, y], ground, range);
        if let Some(scenery) = self.scenery.filter(|_| ground < STREET_LEVEL) {
            scenery.visit(x, y, range, &mut |at, radius| self.obstacles.contacts.add_round(at, radius));
        }
        self.gather_trams(ground);
    }
}

impl CrashStreet for CarStreet<'_> {
    fn gather(&mut self, at: [f64; 2], ground: f64, reach: f64, moving: CarId) {
        self.collect(at, ground, reach, Some(moving));
    }

    fn press(&self, x: f64, y: f64, radius: f64) -> Pressed {
        self.obstacles.contacts.press(x, y, radius)
    }

    fn ground(&self, x: f64, y: f64, max_height: f64) -> Option<f64> {
        self.height(x, y, max_height)
    }

    fn standing(&self) -> &StandingCars {
        self.standing
    }

    fn standing_mut(&mut self) -> &mut StandingCars {
        self.standing
    }

    fn own_parked(&self) -> Option<CarId> {
        self.own_parked
    }

    fn tile_of(&self, x: f64, y: f64) -> Option<usize> {
        tile_index_at(x, y)
    }

    fn parked_count(&self, tile: usize) -> usize {
        self.tiles.parked_count(tile)
    }

    fn parked(&self, spot: ParkedSpot) -> Option<ParkedPlace> {
        self.tiles.parked(spot)
    }

    fn hide_parked(&mut self, spot: ParkedSpot) {
        self.tiles.hide_parked(spot);
    }

    fn traffic(&self, id: u32) -> Option<TrafficCar> {
        self.traffic.car(id).map(TrafficCar::from)
    }

    fn remove_traffic(&mut self, id: u32) {
        if let Some(index) = self.traffic.cars().iter().position(|car| car.id == id) {
            self.traffic.remove(index);
        }
    }

    fn is_blow_told(&self, own: Option<CarId>, foreign: CarId) -> bool {
        self.blows.as_ref().is_some_and(|blows| blows.is_told(own, foreign))
    }

    fn tell_blow(&mut self, own: Option<CarId>, foreign: CarId, push: Push) {
        if let Some(blows) = &mut self.blows {
            blows.tell(own, foreign, push);
        }
    }
}
