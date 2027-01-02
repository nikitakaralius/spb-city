//! Тела для проверки сближения: цепочка кругов вдоль кузова.

use shared::js::{self, atan2, cos, max, sin};

use super::{PlayerCar, TrafficCar};
use crate::physics::standing::{StandingCar, StandingCars};
use crate::traffic::trams::{StreetTram, TramSection};

/// Чей это кузов.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BodyOwner {
    /// Машина потока с этим номером.
    Car(u32),
    Standing,
    Tram(u32),
    /// Машина игрока: скорость вдоль и поперёк кузова.
    Player {
        speed: f64,
        side_speed: f64,
    },
}

const MAX_CIRCLES: usize = 8;

/// Кузов для проверки сближения.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub owner: BodyOwner,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub speed: f64,
    /// Радиус кругов.
    pub radius: f64,
    pub half_length: f64,
    /// Будущее положение, а не настоящее.
    pub is_ghost: bool,
    circles: [[f64; 2]; MAX_CIRCLES],
    circle_count: usize,
}

struct Spot {
    x: f64,
    y: f64,
    z: f64,
    yaw: f64,
}

impl Body {
    fn new(owner: BodyOwner, spot: Spot, speed: f64, half_length: f64, radius: f64) -> Self {
        let Spot { x, y, z, yaw } = spot;
        let (dx, dy) = (sin(yaw), cos(yaw));
        let circle_count = (half_length / 1.35).ceil() as usize;
        let spacing = ((half_length - radius) / max(1.0, circle_count as f64 - 1.0)) * 2.0;
        let circles = std::array::from_fn(|i| {
            let offset = if circle_count > 1 { -(half_length - radius) + spacing * i as f64 } else { 0.0 };
            [x + dx * offset, y + dy * offset]
        });
        Self { owner, x, y, z, yaw, speed, radius, half_length, is_ghost: false, circles, circle_count }
    }

    pub(super) fn of_car(car: &TrafficCar) -> Self {
        let spot = Spot { x: car.x, y: car.y, z: car.z, yaw: car.yaw };
        Self::new(BodyOwner::Car(car.id), spot, car.speed, car.half_length, car.half_width)
    }

    fn of_standing(car: &StandingCar) -> Self {
        Self::new(BodyOwner::Standing, Spot { x: car.x, y: car.y, z: car.z, yaw: car.yaw }, 0.0, 2.3, 1.0)
    }

    fn of_player(car: &PlayerCar) -> Self {
        let owner = BodyOwner::Player { speed: car.speed, side_speed: car.side_speed };
        let speed = js::hypot(&[car.speed, car.side_speed]);
        Self::new(owner, Spot { x: car.x, y: car.y, z: car.ground, yaw: car.yaw }, speed, 2.3, 0.98)
    }

    fn of_tram(tram: &StreetTram, TramSection { x, y, yaw }: TramSection, half_length: f64) -> Self {
        let spot = Spot { x, y, z: tram.height.unwrap_or(0.0), yaw };
        Self::new(BodyOwner::Tram(tram.id), spot, tram.speed, half_length, 1.28)
    }

    pub fn circles(&self) -> &[[f64; 2]] {
        &self.circles[..self.circle_count]
    }

    pub fn is_car(&self, id: u32) -> bool {
        self.owner == BodyOwner::Car(id)
    }

    pub fn car_id(&self) -> Option<u32> {
        match self.owner {
            BodyOwner::Car(id) => Some(id),
            _ => None,
        }
    }

    pub fn is_player(&self) -> bool {
        matches!(self.owner, BodyOwner::Player { .. })
    }

    /// Скорость вдоль направления, не меньше нуля.
    pub fn speed_along(&self, dx: f64, dy: f64) -> f64 {
        let along = sin(self.yaw) * dx + cos(self.yaw) * dy;
        let BodyOwner::Player { speed, side_speed } = self.owner else { return max(0.0, self.speed * along) };
        let side = cos(self.yaw) * dx - sin(self.yaw) * dy;
        max(0.0, speed * along + side_speed * side)
    }
}

/// Вагон там, где он будет через секунду-другую, чтобы ему заранее уступали.
fn tram_ghosts(tram: &StreetTram) -> impl Iterator<Item = Body> + '_ {
    [0.8, 1.6].into_iter().map(|seconds| {
        let at = tram.path_distance + tram.speed * seconds;
        let (point, behind) = (tram.point_at(at), tram.point_at(at - 2.0));
        let yaw = atan2(point[0] - behind[0], point[1] - behind[1]);
        Body { is_ghost: true, ..Body::of_tram(tram, TramSection { x: point[0], y: point[1], yaw }, 1.3) }
    })
}

/// Тела всего, во что машина может въехать. Машинам потока оставляет их собственные.
pub(super) fn collect(cars: &mut [TrafficCar], standing: &StandingCars, player: Option<&PlayerCar>, trams: &[StreetTram]) -> Vec<Body> {
    let mut bodies = Vec::with_capacity(cars.len() + standing.len());
    for car in cars {
        let body = Body::of_car(car);
        car.body = Some(body);
        bodies.push(body);
    }
    bodies.extend(standing.iter().filter(|(_, car)| car.is_shown).map(|(_, car)| Body::of_standing(car)));
    bodies.extend(player.map(Body::of_player));
    let placed = || trams.iter().filter_map(|tram| tram.place.map(|place| (tram, place)));
    for (tram, place) in placed() {
        bodies.extend(place.sections.map(|section| Body::of_tram(tram, section, 6.6)));
    }
    for (tram, _) in placed().filter(|(tram, place)| tram.speed > 1.0 && place.distance < 450.0) {
        bodies.extend(tram_ghosts(tram));
    }
    bodies
}
