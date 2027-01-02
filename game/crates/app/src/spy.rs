//! Игра глазами проверок: что сейчас происходит, словами. Менять игру отсюда нельзя.

use crate::game::Game;
use crate::world::World;
use play::weapon::crates::CrateKind;
use serde_json::{Value, json};

/// Ящики дальше проверкам не нужны.
const NEAR: f64 = 400.;

pub fn describe(game: &Game) -> Value {
    let world = &game.world;
    let World { player, screen, net, battle, weapon, car, police, outdoors, streets, .. } = world;
    let session = net.session.as_ref();
    let peers: Vec<Value> = session
        .map_or(&[][..], |session| session.around())
        .iter()
        .map(|peer| {
            json!({
                "name": peer.name, "x": peer.place.x, "y": peer.place.y, "height": peer.place.height,
                "mode": format!("{:?}", peer.place.mode), "health": peer.walking.health,
            })
        })
        .collect();
    let gun = weapon.gun();
    let crates: Vec<Value> = gun
        .iter()
        .flat_map(|gun| gun.crates.all())
        .filter(|found| found.stock.as_ref().is_some_and(|stock| !stock.pack.is_empty()))
        .filter(|found| (found.place.x - player.x).hypot(found.place.y - player.y) < NEAR)
        .map(|found| json!({ "x": found.place.x, "y": found.place.y, "isWeapon": matches!(found.kind, CrateKind::Weapon(_)) }))
        .collect();
    let fight = battle.fight.as_ref();
    let circle = fight.and_then(|fight| fight.round.circle(net.time(world.moment.now)));
    let vehicle = &car.vehicle.state;
    json!({
        "page": format!("{:?}", screen.page()),
        "isVeiled": world.is_veiled,
        "mode": format!("{:?}", player.mode),
        "x": player.x, "y": player.y, "height": player.eye_height, "camera": player.camera_height, "yaw": player.yaw, "pitch": player.pitch,
        "health": player.health.life.value,
        "isCaptured": world.input.is_captured,
        "car": { "x": vehicle.x, "y": vehicle.y, "speed": vehicle.speed },
        "parked": car.vehicle.parked().and_then(|id| streets.standing.get(id)).map(|car| [car.x, car.y]),
        "gun": gun.and_then(|gun| gun.name()).map(|name| json!({ "name": format!("{name:?}"), "loaded": gun.map(|gun| gun.arsenal.rounds(name).loaded) })),
        "stars": police.level(),
        "time": format!("{:?}", outdoors.day.time()),
        "quality": game.stage.scene.graphics.requested,
        "net": session.map(|session| json!({
            "isReady": session.is_ready(), "peers": peers, "kills": session.fight.kills,
            "refused": session.refused().map(|reason| format!("{reason:?}")),
        })),
        "battle": fight.map(|fight| json!({
            "screen": format!("{:?}", fight.story.screen()),
            "phase": format!("{:?}", fight.round.phase()),
            "left": fight.round.data().map(|data| data.left),
            "place": fight.round.result().map(|result| result.place),
            "circle": circle.map(|circle| [circle.x, circle.y, circle.radius]),
        })),
        "crates": crates,
    })
}
