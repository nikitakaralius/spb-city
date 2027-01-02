//! Из города в бой и обратно. Старая игра для этого открывала страницу заново, здесь заново начинаются только части,
//! у которых в бою другие правила.

use crate::part::Part;
use crate::parts::car::with_fleet;
use crate::parts::net::{Net, server_of};
use crate::parts::player::{Player, act};
use crate::parts::police::Police;
use crate::world::World;
use play::battle::BattleView;
use play::battle::story::passage::{is_battle, other_side};
use play::health::Health;
use play::health::feet::Feet;
use render::stage::Stage;
use world::player::{Arrival, Input};

pub fn cross(world: &mut World, stage: &mut Stage) {
    Net::leave(world, stage);
    world.launch.is_battle = !world.launch.is_battle;
    let (is_fight, now) = (world.launch.is_battle, world.moment.now);
    let address = world.platform.home.address();
    if is_battle(&address) != is_fight {
        world.platform.home.set_address(&other_side(&address));
    }

    world.car.vehicle.leave(&mut world.streets.standing);
    with_fleet(world, |fleet| fleet.set(&[]));
    act(world, 0., Input::default(), |body, moment| {
        body.cancel_jump();
        let at = [body.player.x, body.player.y];
        body.glide = Default::default();
        body.player.mode = shared::motion::PlayerMode::Walk;
        body.place(moment, at, 0., None);
    });
    let player = &mut world.player;
    (player.feet, player.health, player.is_jet) = (Feet::new(is_fight), Health::new(is_fight), false);
    (player.scene.is_out, player.scene.is_fighting) = (false, false);
    world.weapon.start_over(is_fight, now);
    world.police.start_over(is_fight);
    world.sound.retune(is_fight);
    world.town.around.streaming.kept.clear();
    world.outdoors.play_salute(0.);
    let battle = &mut world.battle;
    (battle.fight, battle.view, battle.is_gathering) = (None, BattleView::default(), false);

    if is_fight {
        super::begin(world);
    } else {
        <Police as Part>::connect(world, stage);
        let place = world.launch.place.unwrap_or_else(Player::usual_place);
        world.player.body.jump_to(Arrival::Walk { at: [place.x, place.y], yaw_degrees: place.heading });
    }
    // в бой без сервера не войти: там останется страница входа
    world.screen.enter(!is_fight || server_of(world).is_some());
    world.holds_veil = false;
}
