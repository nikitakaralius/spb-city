//! Что из транспорта видно в кадре: копии машин, автобусов, трамваев и судов с огнями. Видеокарты здесь нет, её кормит [`VehicleMeshes`].

mod boats;
mod buses;
mod cars;
mod frame;
mod lamps;
mod look;
mod meshes;
mod pools;
mod trams;

use std::collections::HashMap;

use shared::js::{max, min};
use shared::math::{length2, wrap_angle};
use shared::random::Random;

pub use self::boats::WaterLook;
use self::cars::turn_side;
pub use self::cars::{BusRoute, DrawnCar, ParkedTile};
use self::frame::DrawFrame;
pub use self::lamps::Lamps;
pub use self::look::{CarLook, WheelRoll};
pub use self::meshes::{VehicleCopies, VehicleMeshes, car_fragment};
pub use self::pools::{COPY_SIZE, Pool, PoolModel};
use self::pools::{VehiclePools, ViewDistances};
use self::trams::TramLook;
use super::cars::{CarTraffic, TrafficCar, Viewer};
use super::models::VehicleKind;
use super::ships::ShipTraffic;
use super::street::random_car_model;
use super::trams::{StreetTram, TramRails};
use crate::physics::standing::{CarId, StandingCar, StandingCars};

/// Длиннее этого шага кузов не качается.
const LONGEST_FRAME: f64 = 0.05;

/// Откуда и с каким качеством смотрят.
#[derive(Clone, Copy, Debug)]
pub struct VehicleView {
    pub dt: f64,
    pub viewer: Viewer,
    /// 0, 1 или 2.
    pub quality: usize,
    /// Слабое устройство: модели упрощаются раньше.
    pub is_weak: bool,
    /// Строк на экране, на телефоне нет.
    pub screen_rows: Option<f64>,
    pub is_winter: bool,
    /// Растёт, когда стоянки меняются: плитка приехала, машину сдвинули.
    pub parked_version: f64,
}

/// Машина игрока в кадре, её вид хранит тот, кто за неё отвечает.
pub struct PlayerCarDrawing<'a> {
    pub car: DrawnCar<'a>,
    pub look: &'a mut CarLook,
}

/// Что стало с улицами.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreetState {
    #[default]
    Open,
    /// Наводнение началось: машины потока стоят без огней, игрок не за рулём.
    Flooded,
    /// Вода выше 1.7 м: видны только суда.
    UnderWater,
}

/// Весь транспорт, который надо показать.
pub struct VehicleScene<'a> {
    pub traffic: &'a CarTraffic,
    /// Сколько секунд прошло с последнего шага потока: машины показываются чуть впереди.
    pub traffic_lag: f64,
    pub street: StreetState,
    pub player_car: Option<PlayerCarDrawing<'a>>,
    pub standing_cars: &'a StandingCars,
    pub parked: &'a mut dyn Iterator<Item = ParkedTile<'a>>,
    pub trams: &'a mut [StreetTram],
    /// Трамвай, в котором едет игрок.
    pub ridden_tram: Option<u32>,
    pub ships: &'a mut ShipTraffic,
    pub water: WaterLook<'a>,
    pub rails: &'a TramRails,
    pub random: &'a mut dyn Random,
}

/// Откуда смотрел игрок, когда раскладывали стоянки.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ParkedView {
    origin: [f64; 2],
    yaw: f64,
    altitude: f64,
    version: f64,
    quality: usize,
    is_winter: bool,
    is_under_water: bool,
}

/// Копии всего транспорта, обновляются каждый кадр.
#[derive(Default)]
pub struct VehicleDrawing {
    copies: Copies,
    looks: Looks,
}

/// Разложенные копии и откуда смотрели, когда раскладывали стоянки.
struct Copies {
    pools: VehiclePools,
    lamps: Lamps,
    parked_view: Option<ParkedView>,
}

/// Как всё выглядело в прошлом кадре.
#[derive(Default)]
struct Looks {
    cars: HashMap<u32, CarLook>,
    trams: HashMap<u32, TramLook>,
    standing: HashMap<CarId, WheelRoll>,
}

impl Default for Copies {
    fn default() -> Self {
        Self { pools: VehiclePools::new(), lamps: Lamps::new(), parked_view: None }
    }
}

impl Copies {
    fn is_parked_view_stale(&self, view: &VehicleView, street: StreetState) -> bool {
        let Some(parked) = self.parked_view else { return true };
        let viewer = &view.viewer;
        let altitude = viewer.eye_height;
        let (far, high) = if altitude > 60.0 { (14.0, 15.0) } else { (3.5, 3.0) };
        length2(viewer.x - parked.origin[0], viewer.y - parked.origin[1]) > far
            || wrap_angle(viewer.yaw - parked.yaw).abs() > 0.16
            || (altitude - parked.altitude).abs() > high
            || parked.version != view.parked_version
            || parked.quality != view.quality
            || parked.is_winter != view.is_winter
            || parked.is_under_water != (street == StreetState::UnderWater)
    }

    /// Начинает кадр со стоянок. Раскладывает их заново, только когда игрок заметно сдвинулся или повернулся.
    fn start_frame<'a>(
        &'a mut self,
        view: &VehicleView,
        street: StreetState,
        parked: &mut dyn Iterator<Item = ParkedTile<'_>>,
    ) -> (DrawFrame<'a>, Option<VehicleKind>) {
        let hero = self.pools.take_wanted_hero();
        let is_stale = hero.is_some() || self.is_parked_view_stale(view, street);
        let is_under_water = street == StreetState::UnderWater;
        let viewer = view.viewer;
        if is_stale {
            self.parked_view = Some(ParkedView {
                origin: [viewer.x, viewer.y],
                yaw: viewer.yaw,
                altitude: viewer.eye_height,
                version: view.parked_version,
                quality: view.quality,
                is_winter: view.is_winter,
                is_under_water,
            });
        }
        let altitude = max(0.0, viewer.eye_height - 6.0);
        let mut frame = DrawFrame {
            dt: min(LONGEST_FRAME, view.dt),
            viewer,
            origin: self.parked_view.map_or([0.0; 2], |view| view.origin),
            is_weak: view.is_weak,
            is_winter: view.is_winter,
            distances: ViewDistances::new(view.quality, view.is_weak, view.screen_rows),
            altitude_penalty: altitude * altitude,
            pools: &mut self.pools,
            lamps: &mut self.lamps,
        };
        if is_stale {
            frame.pools.clear();
            frame.lamps.clear();
            for tile in parked.take_while(|_| !is_under_water) {
                frame.push_parked_tile(tile, view.quality);
            }
            frame.pools.keep_parked();
            frame.lamps.keep_parked();
        } else {
            frame.pools.restore_parked();
            frame.lamps.restore_parked();
        }
        (frame, hero)
    }
}

impl VehicleDrawing {
    pub fn new() -> Self {
        Self::default()
    }

    /// Наборы копий: порядок не меняется, у каждого своя сетка.
    pub fn pools(&self) -> &[Pool] {
        &self.copies.pools.pools
    }

    pub fn lamps(&self) -> &Lamps {
        &self.copies.lamps
    }

    /// Откуда отсчитаны места копий.
    pub fn origin(&self) -> [f64; 2] {
        self.copies.parked_view.map_or([0.0; 2], |view| view.origin)
    }

    /// Упрощённые модели не дают теней вблизи: там хватает подробных.
    pub fn skips_far_shadows(&self, viewer: &Viewer) -> bool {
        self.copies.parked_view.is_some_and(|view| view.quality > 0) && viewer.eye_height < 60.0
    }

    /// Раскладывает копии всего, что видно. Отвечает моделью, которую пора показать подробнее всего.
    pub fn draw(&mut self, view: &VehicleView, mut scene: VehicleScene<'_>) -> Option<VehicleKind> {
        let (mut frame, hero) = self.copies.start_frame(view, scene.street, scene.parked);
        let is_dry = scene.street != StreetState::UnderWater;
        if is_dry {
            self.looks.push_trams(&mut frame, &mut scene);
        }
        frame.push_boats(&mut scene.ships.ships, scene.water, false);
        frame.push_boats(&mut scene.ships.moored, scene.water, true);
        if is_dry {
            self.looks.push_traffic(&mut frame, &mut scene);
            self.looks.push_standing(&mut frame, scene.standing_cars);
        }
        hero
    }
}

impl Looks {
    fn push_trams(&mut self, frame: &mut DrawFrame<'_>, scene: &mut VehicleScene<'_>) {
        if self.trams.len() > scene.trams.len() {
            self.trams.retain(|id, _| scene.trams.iter().any(|tram| tram.id == *id));
        }
        for tram in scene.trams.iter_mut() {
            let is_ridden = scene.ridden_tram == Some(tram.id);
            frame.push_tram(tram, self.trams.entry(tram.id).or_default(), is_ridden, scene.random);
        }
    }

    fn push_traffic(&mut self, frame: &mut DrawFrame<'_>, scene: &mut VehicleScene<'_>) {
        let traffic = scene.traffic;
        if self.cars.len() > traffic.cars().len() {
            self.cars.retain(|id, _| traffic.car(*id).is_some());
        }
        let is_driving = scene.street == StreetState::Open;
        let is_on_rails = |x: f64, y: f64| scene.rails.is_on_rails(x, y);
        for car in traffic.cars() {
            let look = self.cars.entry(car.id).or_default();
            let mut drawn = drawn_traffic_car(traffic, car, if is_driving { scene.traffic_lag } else { 0.0 });
            if is_driving {
                look.follow(&drawn.motion(turn_side(&traffic.streets, car)), frame.dt, &is_on_rails);
                drawn.lights = look.light_flags();
            }
            match drawn.bus {
                Some(route) => frame.push_bus(&drawn, route, look, scene.random),
                None => frame.push_car(&drawn, look, is_driving),
            }
        }
        if let Some(PlayerCarDrawing { car, look }) = scene.player_car.as_mut().filter(|_| is_driving) {
            // поворотники игрок включает сам
            look.turn_signal_timer = 9.0;
            look.follow(&car.motion(0.0), frame.dt, &is_on_rails);
            car.lights = look.light_flags();
            frame.push_car(car, look, true);
        }
    }

    fn push_standing(&mut self, frame: &mut DrawFrame<'_>, cars: &StandingCars) {
        if self.standing.len() > cars.len() {
            self.standing.retain(|id, _| cars.get(*id).is_some());
        }
        for (id, car) in cars.iter().filter(|(_, car)| car.is_shown) {
            let wheels = self.standing.entry(id).or_default();
            let sway = car.body.map_or([0.0; 6], |body| body.sway);
            let mut look = CarLook::standing(sway, *wheels);
            frame.push_car(&drawn_standing_car(car), &mut look, false);
            *wheels = look.wheels;
        }
    }
}

fn drawn_traffic_car<'a>(traffic: &'a CarTraffic, car: &TrafficCar, lag: f64) -> DrawnCar<'a> {
    let ahead = if car.speed > 0.1 { car.speed * lag } else { 0.0 };
    let scale = car.convoy.as_ref().map_or([1.0; 3], |role| [role.scale.height, role.scale.length, role.scale.width]);
    DrawnCar {
        x: car.x + shared::js::sin(car.yaw) * ahead,
        y: car.y + shared::js::cos(car.yaw) * ahead,
        z: car.z,
        yaw: car.yaw,
        pitch: car.pitch,
        speed: car.speed,
        kind: car.kind,
        color_seed: car.color_seed,
        scale,
        is_body_hidden: false,
        lights: 0,
        bus: car.is_bus.then(|| BusRoute { id: car.id, road: traffic.streets.graph.road(car.road) }),
    }
}

fn drawn_standing_car(car: &StandingCar) -> DrawnCar<'static> {
    let kind = car.kind.and_then(|kind| VehicleKind::from_index(kind as usize));
    DrawnCar {
        x: car.x,
        y: car.y,
        z: car.z,
        yaw: car.yaw,
        pitch: 0.0,
        speed: if car.is_foreign { shared::js::hypot(&[car.vx, car.vy]) } else { 0.0 },
        kind: kind.unwrap_or_else(|| random_car_model(car.color_seed)),
        color_seed: car.color_seed,
        scale: [car.scale.height, car.scale.length, car.scale.width].map(|scale| scale.unwrap_or(1.0)),
        is_body_hidden: car.is_body_hidden,
        lights: if car.lit == 0.0 { 0 } else { car.lit as u32 + 9 },
        bus: None,
    }
}

#[cfg(test)]
mod tests;
