//! Город таким, каким его видят ноги, крюк и здоровье игрока.

use crate::parts::car::Car;
use crate::parts::props::Props;
use crate::parts::streets::Streets;
use play::health::HealthTown;
use play::health::car_contact::PassingCar;
use play::shots::{LooseThing, SolidCar};
use play::shots::{ShotMap, Target, Terrain};
use render::water::WakeBoat;
use shared::city::tile_index_at;
use shared::math::Vec3;
use world::physics::ground::CityGround;
use world::physics::standing::{CarId, StandingCar};
use world::player::{JumpReadiness, TileShape, find_clear_ground, roof_height};
use world::town::Town;
use world::traffic::cars::TrafficCar;
use world::traffic::ships::{Ship, ShipTraffic};
use world::traffic::trams::StreetTram;

const HUMAN_ROOM: f64 = 0.8;
/// Чьи ноги выше, тот перепрыгивает машину.
const LOW_ENOUGH: f64 = 1.2;

/// Всё, что ездит и плавает рядом.
pub struct Traffic<'a> {
    pub ships: &'a ShipTraffic,
    pub festival_ship: Option<[f64; 3]>,
    pub trams: &'a [StreetTram],
    pub buses: Vec<[f64; 3]>,
    pub wakes: Vec<WakeBoat>,
    /// машины, которые могут сбить
    pub cars: Vec<PassingCar>,
}

fn passing(car: &TrafficCar) -> PassingCar {
    let TrafficCar { x, y, z: height, yaw, speed, is_bus, .. } = *car;
    PassingCar { id: car.id.into(), x, y, height, yaw, velocity: PassingCar::along(yaw, speed), is_bus }
}

/// Номера стоящих машин не должны совпасть с номерами едущих.
fn left_standing(CarId(id): CarId, car: &StandingCar) -> PassingCar {
    PassingCar { id: u64::MAX - id, x: car.x, y: car.y, height: car.z, yaw: car.yaw, velocity: [car.vx, car.vy], is_bus: false }
}

impl<'a> Traffic<'a> {
    pub fn of(streets: &'a Streets) -> Self {
        let Streets { traffic, standing, trams, ships, .. } = streets;
        let moving = traffic.cars().iter();
        let sail = |ship: &Ship| WakeBoat { x: ship.x, y: ship.y, heading: ship.heading, speed: ship.speed };
        Self {
            ships,
            festival_ship: None,
            trams: &trams.trams,
            buses: moving.clone().filter(|car| car.is_bus).map(|car| [car.x, car.y, car.yaw]).collect(),
            wakes: ships.ships.iter().map(sail).collect(),
            cars: moving.map(passing).chain(standing.iter().map(|(id, car)| left_standing(id, car))).collect(),
        }
    }
}

/// Дома, крыши и земля вокруг игрока.
pub struct Blocks<'a> {
    pub town: &'a Town,
    pub ground: &'a CityGround,
    pub water_level: f64,
    pub passing: &'a [PassingCar],
    pub streets: &'a Streets,
    pub car: &'a Car,
    pub props: &'a Props,
}

impl world::player::Streets for Blocks<'_> {
    fn tile(&self, tile: usize) -> Option<&TileShape> {
        self.town.shape(tile)
    }

    fn push_from_cars(&self, from: [f64; 2], to: [f64; 2], feet: f64) -> [f64; 2] {
        if let Some(outside) = self.car.crash.block(&self.streets.standing, to) {
            return outside;
        }
        let tile = tile_index_at(to[0], to[1]).filter(|_| feet <= LOW_ENOUGH);
        tile.map_or(to, |tile| self.car.tiles.push_from_parked(tile, from, to))
    }

    fn push_from_props(&self, at: [f64; 2], feet: f64) -> [f64; 2] {
        self.props.loose.push_out(at, feet)
    }
}

impl HealthTown for Blocks<'_> {
    fn cars(&self) -> Vec<PassingCar> {
        self.passing.to_vec()
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn has_ground(&self, x: f64, y: f64) -> bool {
        self.ground.height(x, y, 1.).is_some()
    }

    fn free_near(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        find_clear_ground(self.ground, [x, y], HUMAN_ROOM, |_, _| false)
    }
}

impl Terrain for Blocks<'_> {
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64> {
        self.ground.height(x, y, below.unwrap_or(f64::INFINITY))
    }

    fn has_water(&self, x: f64, y: f64) -> bool {
        self.ground.is_water(x, y)
    }

    fn water_level(&self) -> f64 {
        self.water_level
    }
}

/// Стены и крыши для крюка: за людей и вещи он здесь не цепляется.
impl ShotMap for Blocks<'_> {
    fn roof(&self, x: f64, y: f64) -> f64 {
        roof_height(self, x, y).unwrap_or(0.)
    }

    fn is_solid(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y) || self.ground.landmark_walls.contains(x, y)
    }

    fn push_off_cars(&self, x: f64, y: f64) -> [f64; 2] {
        world::player::Streets::push_from_cars(self, [x, y], [x, y], 0.)
    }

    fn cars(&self) -> Vec<SolidCar> {
        let solid = |car: &PassingCar| SolidCar { x: car.x, y: car.y, yaw: car.yaw, is_bus: car.is_bus, remote_height: None };
        self.passing.iter().map(solid).collect()
    }

    fn things(&self) -> Vec<LooseThing> {
        vec![]
    }

    fn find_person(&self, _: Vec3, _: Vec3, _: f64) -> Option<(Target, f64)> {
        None
    }
}

/// Готово ли место, куда переносят.
pub struct Destination<'a> {
    pub town: &'a Town,
    pub is_mobile: bool,
    pub is_plain: bool,
    pub is_behind_veil: bool,
    pub has_full_walls: bool,
    pub has_sights: bool,
}

impl JumpReadiness for Destination<'_> {
    fn is_mobile(&self) -> bool {
        self.is_mobile
    }

    fn is_plain(&self) -> bool {
        self.is_plain
    }

    fn is_behind_veil(&self) -> bool {
        self.is_behind_veil
    }

    fn has_full_walls(&self) -> bool {
        self.has_full_walls
    }

    fn has_tiles(&self, [x, y]: [f64; 2], radii: [f64; 2]) -> bool {
        self.town.is_ready_around(x, y, radii)
    }

    fn has_sights(&mut self, _: [f64; 2], _: [f64; 2]) -> bool {
        self.has_sights
    }
}
