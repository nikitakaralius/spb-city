//! Машины игроков вблизи: настоящий кузов с подвеской, салоном и людьми вместо машины из потока.

pub mod body;
mod interior;
mod meshes;
mod rider;

use std::collections::HashMap;
use std::f64::consts::PI;

use shared::driving::vehicles::vehicles;
use shared::js::{cos, hypot, sin};

pub use self::body::{BodyMesh, UnexpectedLayout, classic_body, read_vehicle};
pub use self::interior::interior;
pub use self::meshes::CloseCarMeshes;
pub use self::rider::{look_of, seated_player};
use crate::physics::driving::{CabinPose, CarState, Crew, Occupant, WheelSpin, seat_of};

#[cfg(test)]
mod tests;

/// Сколько чужих машин видно целиком и с какого расстояния.
const CLOSE_COUNT: usize = 8;
const CLOSE_DISTANCE: f64 = 105.0;

/// Числа, с которыми шейдер ставит машину.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyPose {
    /// Место в сцене и курс.
    pub place: [f64; 4],
    /// Наклон дороги вперёд, крен, клевок и прыжок кузова.
    pub chassis: [f64; 4],
    /// Поворот передних и задних колёс, руль и наклон дороги вбок.
    pub wheels: [f64; 4],
    /// Фары, стопы, поворотник и задний ход.
    pub lights: [f64; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownCar {
    /// Номер машины в гараже.
    pub model: usize,
    pub pose: BodyPose,
    /// Изнутри своего салона кузов не рисуется: там другая модель.
    pub has_shell: bool,
    pub distance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownRider {
    pub look: usize,
    pub is_driver: bool,
    /// Вправо, вверх, вперёд и рост.
    pub seat: [f64; 4],
    pub pose: BodyPose,
}

/// Что показать в этом кадре.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownCars {
    pub cars: Vec<ShownCar>,
    pub riders: Vec<ShownRider>,
    /// Чьи машины из потока теперь прятать.
    pub hidden: Vec<i32>,
}

/// Своя машина: за рулём или оставленная рядом.
#[derive(Clone, Copy, Debug)]
pub enum OwnBody<'a> {
    Driven { car: &'a CarState, spin: WheelSpin, turn_signal: u32, time: f64 },
    Parked { place: CabinPose, slope_pitch: f64, slope_roll: f64 },
}

/// Куда смотрит игрок и что у него за машина.
pub struct CloseView<'a> {
    pub eye: [f64; 2],
    /// Смотрит из салона.
    pub is_inside: bool,
    /// Номер машины в гараже.
    pub model: usize,
    pub own: Option<OwnBody<'a>>,
    /// Есть ли у машины игрока с этим номером замена из потока.
    pub has_proxy: &'a dyn Fn(i32) -> bool,
}

#[derive(Clone, Copy, Debug)]
struct Rolling {
    x: f64,
    y: f64,
    angle: f64,
}

/// Помнит, на сколько прокатились колёса чужих машин.
#[derive(Clone, Debug, Default)]
pub struct CloseCars {
    rolling: HashMap<i32, Rolling>,
}

struct NearCar {
    id: i32,
    pose: CabinPose,
    distance: f64,
    model: usize,
}

fn near_cars(crew: &Crew, view: &CloseView<'_>) -> Vec<NearCar> {
    let near = |(&id, &pose): (&i32, &CabinPose)| {
        let row = crew.rows.iter().find(|row| row.id == id && row.driver == id)?;
        let distance = hypot(&[pose.x - view.eye[0], pose.y - view.eye[1]]);
        ((view.has_proxy)(id) && distance < CLOSE_DISTANCE).then_some(NearCar { id, pose, distance, model: row.model })
    };
    let mut cars: Vec<NearCar> = crew.cars.iter().filter_map(near).collect();
    cars.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    cars.truncate(CLOSE_COUNT);
    cars
}

fn own_pose(own: &OwnBody<'_>) -> BodyPose {
    match *own {
        OwnBody::Parked { place, slope_pitch, slope_roll } => BodyPose {
            place: [place.x, place.height + 0.05, -place.y, place.yaw],
            chassis: [slope_pitch, 0.0, 0.0, 0.0],
            wheels: [0.0, 0.0, 0.0, slope_roll],
            lights: [0.0; 4],
        },
        OwnBody::Driven { car, spin, turn_signal, time } => {
            let is_lit = time % 0.8 < 0.4;
            let side = match turn_signal {
                4 => -1.0,
                2 => 1.0,
                _ => 0.0,
            };
            let flag = |is_on: bool| f64::from(u8::from(is_on));
            BodyPose {
                place: [car.x, car.ground - 0.1, -car.y, car.heading],
                chassis: [car.slope_pitch, car.roll, car.pitch, car.heave],
                wheels: [spin.front, spin.rear, car.steer_angle, car.slope_roll],
                lights: [1.0, flag(car.is_braking), if is_lit { side } else { 0.0 }, flag(car.gear < 0)],
            }
        }
    }
}

impl CloseCars {
    /// Катит колёса чужой машины по пройденному пути.
    fn roll(&mut self, car: &NearCar) -> f64 {
        let CabinPose { x, y, yaw, .. } = car.pose;
        let before = self.rolling.get(&car.id);
        let travel = before.map_or(0.0, |before| (x - before.x) * sin(yaw) + (y - before.y) * cos(yaw));
        let angle = (before.map_or(0.0, |before| before.angle) + travel / vehicles()[car.model].wheel_radius) % (2.0 * PI);
        self.rolling.insert(car.id, Rolling { x, y, angle });
        angle
    }

    /// Какие машины и кто в них виден целиком.
    pub fn step(&mut self, crew: &Crew, view: &CloseView<'_>) -> ShownCars {
        let mut shown = ShownCars::default();
        let near = near_cars(crew, view);
        self.rolling.retain(|id, _| near.iter().any(|car| car.id == *id));
        for car in &near {
            let angle = self.roll(car);
            let CabinPose { x, y, height, yaw } = car.pose;
            let pose = BodyPose {
                place: [x, height - 0.10, -y, yaw],
                wheels: [angle, angle, 0.0, 0.0],
                lights: [1.0, 0.0, 0.0, 0.0],
                ..BodyPose::default()
            };
            shown.cars.push(ShownCar { model: car.model, pose, has_shell: true, distance: car.distance });
            shown.add_people(crew, car.model, pose, car.id, false);
            shown.hidden.push(car.id);
        }
        if let Some(own) = &view.own {
            let pose = own_pose(own);
            let has_shell = !view.is_inside || crew.is_riding();
            shown.cars.push(ShownCar { model: view.model, pose, has_shell, distance: 0.0 });
            if matches!(own, OwnBody::Driven { .. }) {
                shown.add_people(crew, view.model, pose, crew.current(), view.is_inside);
            }
        }
        shown
    }
}

impl ShownCars {
    /// Сажает людей в машину водителя. Себя изнутри не видно.
    fn add_people(&mut self, crew: &Crew, model: usize, pose: BodyPose, driver: i32, is_inside: bool) {
        let mut rows = crew.seats(driver);
        if rows.is_empty() {
            rows.push(Occupant { id: driver, driver, seat: 0, model });
        }
        for row in rows.iter().filter(|row| row.id != crew.me || !(is_inside || crew.is_riding())) {
            let place = seat_of(model, row.seat);
            let size = if row.seat < 2 { 1.0 } else { 0.86 };
            let seat = [place.right, place.up, place.forward, size];
            self.riders.push(ShownRider { look: look_of(row.id), is_driver: row.seat == 0, seat, pose });
        }
    }
}
