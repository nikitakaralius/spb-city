use shared::driving::drive::{DrivenCar, IDLE};
use shared::driving::vehicles::VehicleProfile;
use shared::js::{cos, sin};
use shared::math::length2;
use world::physics::contacts::Hit;
use world::physics::driving::{CAR_TOP_SPEED, CarState, Crew, NewVehicle};
use world::physics::standing::{StandingCar, StandingCars};
use world::traffic::models::VehicleKind;

use super::fit::{Blocked, CarSpot, blocked_at};
use super::spawn::Wanted;
use super::{DriverLook, Memory, PlayerCar, TurnSignal};
use crate::car::obstacles::{AXLES, CarStreet};

/// Ближе этого к игроку его машину не ставят.
const STEP_ASIDE: f64 = 6.0;
/// Машины потока, которые мешают вернуться на дорогу.
const CLEARED: f64 = 11.0;
const SIDEWAYS: [f64; 8] = [1.75, -1.75, 2.6, -2.6, 3.6, -3.6, 4.8, -4.8];
const FORWARD: [f64; 5] = [0.3, -1.4, 2.0, -2.6, 3.2];
const DRIVER_PITCH: f64 = -0.09;

fn clear_traffic(street: &mut CarStreet<'_>, spot: CarSpot) {
    for index in (0..street.traffic.cars().len()).rev() {
        let car = &street.traffic.cars()[index];
        if length2(car.x - spot.x, car.y - spot.y) < CLEARED {
            street.traffic.remove(index);
        }
    }
}

impl PlayerCar {
    /// Ставит машину заново: без скорости и на первой передаче.
    pub fn reset_at(&mut self, spot: CarSpot, look: &mut DriverLook) {
        let (vehicle, side_acceleration) = (self.state.vehicle, self.state.side_acceleration);
        self.state = CarState {
            drive: DrivenCar { heading: spot.heading, rpm: IDLE, gear: 1, vehicle, side_acceleration, ..DrivenCar::default() },
            x: spot.x,
            y: spot.y,
            ground: spot.ground,
            placement: self.state.placement + 1,
            ..CarState::default()
        };
        *look = DriverLook { yaw: spot.heading, pitch: DRIVER_PITCH };
        self.memory = Memory { last_yaw: spot.heading, stuck_time: 0.0, since_look: 9.0, ..self.memory };
        self.remember_safe_spot();
        self.is_stuck = false;
        self.turn_signal = TurnSignal::Off;
        self.place_eye();
    }

    /// Убирает с улицы оставленную машину.
    pub fn remove_parked(&mut self, standing: &mut StandingCars) {
        if let Some(id) = self.own.parked.take() {
            standing.remove(id);
        }
    }

    fn park_at(&mut self, standing: &mut StandingCars, spot: CarSpot) {
        self.remove_parked(standing);
        self.own.parked = Some(standing.add(StandingCar {
            x: spot.x,
            y: spot.y,
            z: spot.ground - AXLES,
            yaw: spot.heading,
            kind: Some(VehicleKind::Classic),
            color_seed: self.own.color_seed,
            scale: Some(self.car.garage.exterior(self.own.color_seed)),
            ..StandingCar::default()
        }));
    }

    /// Ставит машину у обочины рядом с точкой. Ответ: нашлось ли место.
    pub fn park_near(&mut self, street: &mut CarStreet<'_>, near: CarSpot) -> bool {
        street.own_parked = self.own.parked;
        let at_curb = Wanted { min_distance: STEP_ASIDE, is_at_curb: true };
        let spot = self
            .find_spawn_spot(street, near, at_curb)
            .or_else(|| self.find_spawn_spot(street, near, Wanted { is_at_curb: false, ..at_curb }));
        if let Some(spot) = spot {
            self.park_at(street.standing, spot);
            street.own_parked = self.own.parked;
        }
        spot.is_some()
    }

    /// Сажает игрока в его стоящую машину. Ответ: была ли она.
    pub fn board(&mut self, standing: &mut StandingCars, look: &mut DriverLook) -> bool {
        let Some(&StandingCar { x, y, z, yaw, .. }) = self.own.parked.and_then(|id| standing.get(id)) else { return false };
        self.take_wheel(standing, CarSpot { x, y, heading: yaw, ground: z + AXLES }, look);
        true
    }

    /// Сажает за руль ровно здесь: место уже выбрано, своей машиной или сервером.
    pub fn take_wheel(&mut self, standing: &mut StandingCars, spot: CarSpot, look: &mut DriverLook) {
        self.remove_parked(standing);
        self.reset_at(spot, look);
        self.own.is_driving = true;
        self.cap = CAR_TOP_SPEED;
        self.memory.bump_cell = 0.0;
    }

    /// Берёт машину модели `model` прямо на этом месте. Ответ: есть ли такая модель.
    pub fn take_vehicle(&mut self, standing: &mut StandingCars, model: usize, spot: CarSpot, look: &mut DriverLook) -> bool {
        if !self.car.garage.take(model) {
            return false;
        }
        self.state.vehicle = Some(self.car.garage.profile);
        self.take_wheel(standing, spot, look);
        self.reset_at(spot, look);
        self.car.change_vehicle();
        true
    }

    /// Возвращает застрявшую машину на ближайшую дорогу. Ответ: есть ли она рядом.
    pub fn return_to_road(&mut self, street: &mut CarStreet<'_>, look: &mut DriverLook) -> bool {
        street.own_parked = self.own.parked;
        let super::SafeSpot { x, y, heading, ground } = self.memory.safe;
        let safe = CarSpot { x, y, heading, ground };
        let spot = self
            .find_spawn_spot(street, self.spot(), Wanted { min_distance: 4.0, is_at_curb: false })
            .or_else(|| self.find_spawn_spot(street, safe, Wanted::default()));
        let Some(spot) = spot else { return false };
        clear_traffic(street, spot);
        self.reset_at(spot, look);
        true
    }

    /// Выходит из машины и оставляет её стоять.
    pub fn leave(&mut self, standing: &mut StandingCars) {
        if !self.own.is_driving {
            return;
        }
        self.drop_wheel();
        self.is_stuck = false;
        self.turn_signal = TurnSignal::Off;
        self.state.speed = 0.0;
        self.park_at(standing, self.spot());
    }

    /// Игрок пропал из-за руля вместе с машиной.
    pub fn drop_wheel(&mut self) {
        self.own.is_driving = false;
    }

    /// Меняет модель своей машины, если новый кузов помещается там, где стоит старый. `is_shared`: в салоне есть ещё кто-то.
    pub fn change_vehicle(
        &mut self,
        street: &mut CarStreet<'_>,
        next: &'static VehicleProfile,
        is_shared: bool,
        look: &mut DriverLook,
    ) -> NewVehicle {
        street.own_parked = self.own.parked;
        let parked = self.own.parked.and_then(|id| street.standing.get(id));
        let spot = if self.own.is_driving {
            Some(self.spot())
        } else {
            parked.map(|car| CarSpot { x: car.x, y: car.y, heading: car.yaw, ground: car.z + AXLES })
        };
        let is_blocked = |next: &VehicleProfile| spot.is_some_and(|spot| blocked_at(street, next, spot) != Blocked::Free);
        let answer = self.car.garage.select(next, is_shared, is_blocked);
        if answer == NewVehicle::Changed {
            self.state.vehicle = Some(next);
            if self.own.is_driving {
                self.reset_at(self.spot(), look);
                self.car.change_vehicle();
            }
        }
        answer
    }

    /// Раз в кадр: кузов стоящей машины рисует `CloseCars`, а не поток, и размер у него свой.
    pub fn dress_parked(&mut self, standing: &mut StandingCars) {
        if self.dressed != self.own.parked
            && let Some(car) = self.dressed.and_then(|id| standing.get_mut(id))
        {
            car.is_body_hidden = false;
        }
        self.dressed = self.own.parked;
        if let Some(car) = self.own.parked.and_then(|id| standing.get_mut(id)) {
            car.scale = Some(self.car.garage.exterior(car.color_seed));
            car.is_body_hidden = true;
        }
    }

    /// Чем занято место, если поставить туда кузов.
    pub fn blocked_at(&self, street: &mut CarStreet<'_>, spot: CarSpot) -> Blocked {
        street.own_parked = self.own.parked;
        blocked_at(street, self.car.garage.profile, spot)
    }

    /// Место рядом с машиной, куда выходит водитель: точка и земля под ней.
    pub fn exit_spot(&self, street: &mut CarStreet<'_>, crew: &Crew, from: Option<CarSpot>) -> [f64; 3] {
        street.own_parked = self.own.parked;
        let spot = from.unwrap_or_else(|| self.spot());
        let (s, c) = (sin(spot.heading), cos(spot.heading));
        let mut best: Option<(f64, [f64; 3])> = None;
        for sideways in SIDEWAYS {
            for forward in FORWARD {
                let (x, y) = (spot.x + c * sideways + s * forward, spot.y - s * sideways + c * forward);
                let Some(ground) = street.height(x, y, spot.ground + 0.35).filter(|ground| (ground - spot.ground).abs() <= 0.5)
                else {
                    continue;
                };
                if street.ground.is_inside_building(x, y) || !crew.touching([x, y], ground, 1.7, 0.38).is_empty() {
                    continue;
                }
                street.collect([x, y], spot.ground, 2.0, None);
                if street.obstacles.contacts.press(x, y, 0.42).hit != Hit::Nothing {
                    continue;
                }
                let on_road = if street.is_on_road(x, y) { 6.0 } else { 0.0 };
                let score = sideways.abs() * 1.3 + forward.abs() * 0.4 + on_road + if sideways < 0.0 { 0.3 } else { 0.0 };
                if best.is_none_or(|(least, _)| score < least) {
                    best = Some((score, [x, y, ground]));
                }
            }
        }
        best.map_or([spot.x, spot.y, spot.ground], |(_, place)| place)
    }
}
