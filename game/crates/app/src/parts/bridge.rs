//! Дворцовый мост по просьбе игрока или соседей по серверу. Образец: `raisePalaceBridge` в `client/src/engine/page/city/ground-height.ts`.

use crate::parts::player::act;
use crate::world::World;
use shared::math::length2;
use shared::motion::PlayerMode;
use world::player::{self, Hold};

const MIDDLE: [f64; 2] = [-430., 240.];
/// Набережная, с которой мост виден целиком: место и курс.
const SHORE: ([f64; 2], f64) = ([-262., 196.], 287.);
/// Ближе этого пешеход стоит на самом мосту.
const ON_BRIDGE: f64 = 130.;
/// Дальше этого моста не видно: пешеходу и остальным.
const OUT_OF_SIGHT: [f64; 2] = [450., 900.];

fn distance(world: &World) -> f64 {
    length2(world.player.x - MIDDLE[0], world.player.y - MIDDLE[1])
}

fn stand_on_shore(world: &mut World) {
    let (at, yaw) = SHORE;
    act(world, 0., player::Input::default(), |body, moment| {
        if body.player.mode == PlayerMode::Fly {
            body.set_mode(moment, PlayerMode::Walk);
        }
        body.place(moment, at, yaw, None);
    });
}

/// Разводит или сводит мост. Пешехода с него убирает на берег.
pub fn raise(world: &mut World, is_raised: bool) {
    if !world.ground.palace_bridge.set_raised(is_raised) {
        return;
    }
    world.screen.say(if is_raised { "Дворцовый мост разводится" } else { "Дворцовый мост сводится" }, world.moment.now);
    if is_raised && world.player.mode == PlayerMode::Walk && distance(world) < ON_BRIDGE {
        stand_on_shore(world);
    }
}

/// Игрок сам просит развести или свести: издалека его подводят к мосту.
pub fn toggle(world: &mut World) {
    let is_raised = !world.ground.palace_bridge.is_raising();
    raise(world, is_raised);
    let mode = world.player.mode;
    let far = OUT_OF_SIGHT[usize::from(mode != PlayerMode::Walk)];
    if is_raised && mode != PlayerMode::Boat && !world.player.is_carried() && world.player.body.hold == Hold::Free && distance(world) > far
    {
        stand_on_shore(world);
    }
}
