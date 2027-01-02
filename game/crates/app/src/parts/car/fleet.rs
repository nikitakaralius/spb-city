//! Общие машины боя: через них `play::battle::garage::Garage` ставит, сажает и высаживает.

use super::{on_street, pedestrian, take_news};
use crate::world::World;
use play::battle::garage::Fleet;
use play::car::{BattleFleet, FoundCar, can_board};

fn act<T>(world: &mut World, work: impl FnOnce(&mut BattleFleet<'_, '_>) -> T) -> T {
    let (person, mut news) = (pedestrian(&world.player), vec![]);
    let mut fleet = std::mem::take(&mut world.car.fleet);
    let answer = on_street(world, |seat, street, _| {
        work(&mut BattleFleet {
            fleet: &mut fleet,
            car: seat.vehicle,
            street,
            crash: seat.crash,
            crew: seat.crew,
            person,
            look: &mut seat.look,
            news: &mut news,
        })
    });
    world.car.fleet = fleet;
    for piece in news {
        take_news(world, piece);
    }
    answer
}

/// Даёт гаражу боя машины города. Посадка и выход уже применены к игроку, когда вызов вернулся.
pub fn with_fleet<T>(world: &mut World, work: impl FnOnce(&mut dyn Fleet) -> T) -> T {
    act(world, |fleet| work(fleet))
}

/// Кадр боя: сажает, как готов салон, и убирает стоянки из-под общих машин.
pub(super) fn step(world: &mut World, dt: f64) {
    act(world, |fleet| fleet.step(dt));
}

/// Игрок просит посадить его в машину под рукой. true: решит сервер, просьба лежит в `Car::asked`.
pub(super) fn ask(world: &mut World) -> bool {
    if !can_board(&world.car.vehicle, &world.streets.standing, &pedestrian(&world.player)) {
        return false;
    }
    world.car.asked = act(world, |fleet| fleet.near());
    world.car.asked.is_some()
}

/// Свободные машины для миникарты.
pub(super) fn free(world: &World) -> Vec<FoundCar> {
    let standing = &world.streets.standing;
    world.car.fleet.free().filter_map(|id| standing.get(id)).map(|car| FoundCar { x: car.x, y: car.y, z: car.z }).collect()
}
