use shared::js::{cos, hypot, sin};

use crate::police::world::{CarId, PoliceWorld, StreetCar};
use crate::road::dodge::Obstacle;

const NEAR: f64 = 60.0;
const TRAM_STEPS: [f64; 3] = [-5.0, 0.0, 5.0];
const WIDE: f64 = 1.4;
const NARROW: f64 = 1.0;
const BUS_ROOM: f64 = 11.0;
const CAR_ROOM: f64 = 8.0;

/// Что объезжать этой машине: поток, стоящие машины и вагоны трамваев рядом с ней.
pub fn obstacles_around(world: &dyn PoliceWorld, own: CarId, [x, y]: [f64; 2]) -> Vec<Obstacle> {
    let others = world.street_cars().into_iter().filter(|car| car.id != Some(own));
    let cars = others.map(|car| Obstacle { x: car.x, y: car.y, size: if car.is_bus { WIDE } else { NARROW } });
    let trams = world.trams();
    let sections = trams.iter().flat_map(|sections| sections.iter().map(|&[x, y, _]| (x, y, sections[0][2])));
    let wagons =
        sections.flat_map(|(x, y, yaw)| TRAM_STEPS.map(|step| Obstacle { x: x + sin(yaw) * step, y: y + cos(yaw) * step, size: WIDE }));
    cars.chain(wagons).filter(|one| (one.x - x).abs() < NEAR && (one.y - y).abs() < NEAR).collect()
}

/// Не стоит ли здесь уже машина.
pub fn is_free(world: &dyn PoliceWorld, x: f64, y: f64) -> bool {
    let room = |car: &StreetCar| if car.is_bus { BUS_ROOM } else { CAR_ROOM };
    world.street_cars().iter().all(|car| hypot(&[car.x - x, car.y - y]) > room(car))
}
