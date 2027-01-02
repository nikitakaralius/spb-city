//! Машина на экране: приборы, метка над крышей, точка на миникарте и выбор машины из меню.

use super::{Car, fleet, on_street, pedestrian, return_to_road};
use crate::screen::command::Command;
use crate::world::World;
use canvas::Canvas;
use play::car::{CarFinder, Dash, FoundCar, can_board, draw_found, draw_shared};
use shared::driving::vehicles::{VehicleProfile, vehicles};
use shared::motion::PlayerMode;

fn choose(world: &mut World, next: &'static VehicleProfile) {
    let is_shared = world.car.crew.is_riding() || world.car.crew.is_together();
    let answer = on_street(world, |seat, street, _| seat.vehicle.change_vehicle(street, next, is_shared, &mut seat.look));
    if let Some(words) = answer.refusal() {
        world.car.said = Some(words.to_owned());
    }
}

impl Car {
    /// Исполняет просьбы из меню и кладёт на экран всё, что видно о машине.
    pub fn report(world: &mut World) {
        let asked = world.screen.take(|command| match command {
            Command::Car(id) => vehicles().iter().find(|vehicle| vehicle.id == *id),
            _ => None,
        });
        if let Some(next) = asked {
            choose(world, next);
        }
        if world.screen.take(|command| matches!(command, Command::ReturnToRoad).then_some(())).is_some() && world.car.is_at_wheel() {
            return_to_road(world);
        }

        let shared = fleet::free(world);
        let World { car, screen, player, streets, launch, moment, .. } = world;
        if let Some(words) = car.said.take() {
            screen.say(words, moment.now);
        }
        let (vehicle, at) = (&car.vehicle, [player.x, player.y]);
        screen.shown.car = Some(vehicle.car.garage.profile.id);
        if car.is_at_wheel() {
            screen.shown.is_car_stuck = vehicle.is_stuck && !launch.is_battle;
            screen.shown.dash = Some(Dash::new(&vehicle.state, vehicle.car.camera.is_inside()));
            return;
        }
        let yaw = player.yaw;
        let is_shared = launch.is_battle;
        if is_shared {
            let draw = move |canvas: &mut Canvas, scale, edge| draw_shared(canvas, &shared, at, yaw, scale, edge);
            screen.shown.mini_marks.push(Box::new(draw));
        }
        let Some(parked) = vehicle.parked().and_then(|id| streets.standing.get(id)) else { return };
        let found = FoundCar { x: parked.x, y: parked.y, z: parked.z };
        let finder = CarFinder { is_shared, advice: car.advice };
        let is_near = can_board(vehicle, &streets.standing, &pedestrian(player));
        let is_on_foot = player.mode == PlayerMode::Walk;
        screen.shown.car_offer = finder.offer(Some(found), at, is_on_foot, is_near, car.boarding.is_car_marked(), screen.camera());
        if !is_shared {
            screen.shown.mini_marks.push(Box::new(move |canvas: &mut Canvas, scale, edge| draw_found(canvas, found, at, yaw, scale, edge)));
        }
    }
}
