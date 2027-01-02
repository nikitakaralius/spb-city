use world::physics::contacts::Pressed;
use world::physics::standing::{CarId, ParkedSpot, StandingCars};
use world::traffic::cars::{self, BodyScale};
use world::traffic::models::VehicleKind;

use crate::net::track::Push;

/// Машина потока в тот миг, когда её задели.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrafficCar {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub speed: f64,
    pub kind: VehicleKind,
    pub color_seed: f64,
    pub scale: Option<BodyScale>,
    pub is_bus: bool,
    pub is_in_convoy: bool,
}

impl From<&cars::TrafficCar> for TrafficCar {
    fn from(car: &cars::TrafficCar) -> Self {
        let &cars::TrafficCar { x, y, z, yaw, speed, kind, color_seed, is_bus, .. } = car;
        let scale = car.convoy.as_ref().map(|role| role.scale);
        Self { x, y, z, yaw, speed, kind, color_seed, scale, is_bus, is_in_convoy: car.convoy.is_some() }
    }
}

/// Припаркованная машина в осях города. `look`: цвет, с единицы стоит на тротуаре.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParkedPlace {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub look: f64,
}

/// Улица, по которой летят битые машины.
pub trait CrashStreet {
    /// Собирает препятствия вокруг точки. `moving`: битая машина, которую сейчас двигают, сама себе не мешает.
    fn gather(&mut self, at: [f64; 2], ground: f64, reach: f64, moving: CarId);

    /// Выталкивает круг из собранного.
    fn press(&self, x: f64, y: f64, radius: f64) -> Pressed;

    /// Высота земли не выше `max_height`.
    fn ground(&self, x: f64, y: f64, max_height: f64) -> Option<f64>;

    fn standing(&self) -> &StandingCars;

    fn standing_mut(&mut self) -> &mut StandingCars;

    /// Машина самого игрока, пока он из неё вышел. Её не забывают.
    fn own_parked(&self) -> Option<CarId>;

    fn tile_of(&self, x: f64, y: f64) -> Option<usize>;

    /// Сколько мест на стоянке плитки.
    fn parked_count(&self, tile: usize) -> usize;

    /// Пусто, если плитки нет или машину уже убрали.
    fn parked(&self, spot: ParkedSpot) -> Option<ParkedPlace>;

    /// Убирает машину со стоянки, в том числе из нарисованных.
    fn hide_parked(&mut self, spot: ParkedSpot);

    fn traffic(&self, id: u32) -> Option<TrafficCar>;

    fn remove_traffic(&mut self, id: u32);

    /// Об этом ударе о чужую машину уже рассказала её игра. `own`: своя битая машина, пусто: машина игрока.
    fn is_blow_told(&self, _own: Option<CarId>, _foreign: CarId) -> bool {
        false
    }

    /// Своя машина толкнула чужую: двигать её будет другая игра.
    fn tell_blow(&mut self, _own: Option<CarId>, _foreign: CarId, _push: Push) {}
}
