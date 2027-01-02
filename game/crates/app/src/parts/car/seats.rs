//! Своя машина глазами сети: пассажир выходит рядом с чужой или забирает её руль.

use super::on_street;
use crate::world::World;
use play::car::{CarSpot, shove_car};
use play::net::track::Push;
use shared::motion::PlayerMode;
use world::physics::driving::CabinPose;

fn spot_of(CabinPose { x, y, height, yaw }: CabinPose) -> CarSpot {
    CarSpot { x, y, heading: yaw, ground: height }
}

/// Куда выйти из машины, которая стоит здесь.
pub fn exit_spot(world: &mut World, car: CabinPose) -> [f64; 3] {
    on_street(world, |seat, street, _| seat.vehicle.exit_spot(street, seat.crew, Some(spot_of(car))))
}

/// Берёт машину этой модели на этом месте. Ответ: есть ли такая модель.
pub fn take(world: &mut World, model: usize, place: CabinPose) -> bool {
    on_street(world, |seat, street, _| seat.vehicle.take_vehicle(street.standing, model, spot_of(place), &mut seat.look))
}

/// Чужая машина толкнула свою. `car`: 0 у игрока, иначе номер полицейской.
pub fn shoved(world: &mut World, car: u8, push: Push) {
    if car == 0 {
        if world.player.mode != PlayerMode::Car {
            return;
        }
        let World { car, player, .. } = world;
        let strength = push.strength();
        shove_car(&mut car.vehicle.state, push);
        car.crash.crunch([car.vehicle.state.x, car.vehicle.state.y], strength);
        player.change(|body, health, scene| health.crash(body, scene, strength));
        return;
    }
    let units = world.police.police.iter().flat_map(|police| police.chase.units());
    let Some(body) = units.into_iter().find(|unit| unit.number == car).map(|unit| unit.car) else { return };
    on_street(world, |seat, street, _| seat.crash.shove(street, body, push));
}
