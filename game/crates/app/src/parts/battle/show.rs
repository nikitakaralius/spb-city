//! Бой на экране: самолёт, купола, стена круга, самокаты, карты и музыка.

use super::Battle;
use crate::parts::battle::arena::in_town;
use crate::parts::car;
use crate::screen::map::big::Sight;
use crate::world::World;
use canvas::Canvas;
use play::battle::air::{gliders::Flyer, sway};
use play::battle::scooters::{Street, draw_map};
use play::battle::zone::{CityMap, ZoneView, draw_big, draw_mini, wall_circle};
use play::net::protocol::Phase;
use render::stage::Stage;
use sound::music::{BattleFacts, BattlePhase, Circle};

/// Круг виден и тому, кто только что открыл карту: он рисует сам себя в точках страницы.
const PAGE_RATIO: f64 = 1.;

pub fn show(world: &mut World, stage: &mut Stage) {
    let now = world.net.time(world.moment.now);
    super::sky::show(world, stage);
    let Battle { fight, wall, sky, .. } = &mut world.battle;
    let Some(fight) = fight else {
        wall.show(&mut stage.scene, None);
        return;
    };
    let plane = fight.round.plane(now).map(|plane| sway(plane, now));
    sky.layers.show_plane(&mut stage.scene, plane.as_ref());
    wall.show(&mut stage.scene, wall_circle(&fight.round, now).as_ref());
    let pilot = world.net.session.as_ref().and_then(|session| session.pilot()).map(Flyer::from);
    let wings = pilot.map_or_else(Vec::new, |pilot| fight.air.wings(&pilot));
    sky.layers.show_canopies(&mut stage.scene, &wings, false);
    show_scooters(world, stage);
}

fn show_scooters(world: &mut World, stage: &mut Stage) {
    let (player, scene, can_board_car) = (world.player.as_body(), world.player.scene(), car::can_board(world));
    let Some(mut fight) = world.battle.fight.take() else { return };
    let mut layers = std::mem::take(&mut world.battle.scooters);
    let mut feet = std::mem::replace(&mut world.player.feet, play::health::feet::Feet::new(true));
    let session = world.net.session.take();
    let now = world.moment.now;
    in_town(world, |town| {
        let street = Street {
            player: &player,
            scene: &scene,
            feet: &mut feet,
            town,
            round: &fight.round,
            peers: session.as_ref().map_or(&[], |session| session.around()),
            is_ready: session.as_ref().is_some_and(|session| session.is_ready()),
            can_board_car,
            now,
        };
        fight.scooters.draw(&mut stage.scene, &mut layers, &street);
    });
    world.net.session = session;
    world.player.feet = feet;
    (world.battle.scooters, world.battle.fight) = (layers, Some(fight));
}

const fn heard_phase(phase: Phase) -> BattlePhase {
    match phase {
        Phase::Gathering => BattlePhase::Gathering,
        Phase::Flight => BattlePhase::Flight,
        Phase::Fight => BattlePhase::Fight,
        Phase::Over => BattlePhase::Over,
    }
}

/// Кладёт на экран всё, что видно о бое, и говорит музыке, как он идёт.
pub fn report(world: &mut World) {
    let now = world.net.time(world.moment.now);
    let is_ready = world.net.is_ready();
    let body = world.player.as_body();
    let World { battle, screen, sound, .. } = world;
    let Some(fight) = &battle.fight else { return };
    let (at, yaw) = ([body.x, body.y], body.yaw);
    let shown = &mut screen.shown;
    shown.battle = Some(battle.view.clone());
    let result = fight.round.result();
    shown.is_victory = result.is_some_and(|result| result.place == 1);
    shown.finish = fight.story.finish.is_shown.then(|| fight.story.finish.filled(world.moment.now));
    if let Some(view) = ZoneView::new(&fight.round, at, yaw, now) {
        shown.mini_marks.insert(0, Box::new(move |canvas: &mut Canvas, scale, edge| draw_mini(canvas, &view, scale, edge)));
        shown.map_marks.push(Box::new(move |canvas: &mut Canvas, sight: &Sight| {
            draw_big(CityMap { canvas, place: &|at| sight.place(at), scale: sight.meter(), pixel_ratio: PAGE_RATIO }, &view);
        }));
    }
    let scooters = fight.scooters.clone();
    shown.mini_marks.push(Box::new(move |canvas: &mut Canvas, scale, edge| {
        draw_map(canvas, at, yaw, &scooters.on_map(&body, scale, edge), scale, edge);
    }));
    let zone = |data: &play::net::protocol::Round| Circle { stage: data.zone.stage.into(), since: data.zone.since, until: data.zone.until };
    sound.mood.battle = is_ready.then(|| BattleFacts {
        phase: fight.round.phase().map(heard_phase),
        zone: fight.round.data().map(zone),
        now,
        out: result.is_some(),
    });
    sound.mood.place = result.map(|result| result.place.into());
    let (air, scooters) = (battle.view.air, battle.view.scooters);
    (sound.hum.plane, sound.hum.wind) = (air.motor, air.wind);
    (sound.hum.own_scooter, sound.hum.other_scooter) = (scooters.own, scooters.other);
}
