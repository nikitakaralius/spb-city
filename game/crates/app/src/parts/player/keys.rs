//! Клавиши игрока. Образец: `client/src/engine/page/ui/controls/hotkey-actions.ts`.

use super::{act, on_feet};
use crate::input::Input;
use crate::world::World;
use play::battle::is_allowed;
use shared::motion::PlayerMode;
use world::player;

/// Что зажато, словами движения.
pub fn held(input: &Input) -> player::Input {
    player::Input {
        forward: input.axis(&["KeyW", "ArrowUp"], &["KeyS", "ArrowDown"]),
        side: input.axis(&["KeyD", "ArrowRight"], &["KeyA", "ArrowLeft"]),
        is_fast: input.is_any_down(&["ShiftLeft", "ShiftRight"]),
        is_up: input.is_down("Space"),
        is_down: input.is_any_down(&["KeyC", "ControlLeft"]),
    }
}

/// Режим, который просит клавиша. Второе нажатие возвращает пешком.
fn mode_of(code: &str, now: PlayerMode) -> Option<(&'static str, PlayerMode)> {
    let toggled = |mode| if now == mode { PlayerMode::Walk } else { mode };
    match code {
        "KeyF" => Some(("car", toggled(PlayerMode::Car))),
        "KeyJ" => Some(("fly", toggled(PlayerMode::Fly))),
        "KeyB" => Some(("boat", toggled(PlayerMode::Boat))),
        "KeyG" => Some(("walk", PlayerMode::Walk)),
        _ => None,
    }
}

/// Просит сменить способ двигаться, если бой это разрешает.
pub fn request_mode(world: &mut World, action: &str, mode: PlayerMode) {
    if !world.launch.is_battle || is_allowed(action, Some(world.player.mode)) {
        act(world, 0., player::Input::default(), |body, moment| body.request_mode(moment, mode));
    }
}

/// true: нажатие потрачено, зажатой клавиша не считается.
pub fn press(world: &mut World, code: &str) -> bool {
    let mode = world.player.mode;
    if let Some((action, wanted)) = mode_of(code, mode) {
        request_mode(world, action, wanted);
        return true;
    }
    match code {
        "KeyE" => {
            let Some(action) = world.player.nearby.action else { return false };
            act(world, 0., player::Input::default(), |body, moment| body.act(moment, action));
            true
        }
        "KeyQ" => {
            on_feet(world, |feet, ground, camera| feet.fire_grapple(ground, camera));
            true
        }
        "KeyC" => {
            let (body, scene) = (world.player.as_body(), world.player.scene());
            world.player.feet.press(&body, &scene);
            false
        }
        "Space" => {
            if on_feet(world, |feet, ground, _| feet.release_grapple(ground)) {
                return true;
            }
            world.player.wants_jump |= mode == PlayerMode::Walk;
            false
        }
        _ => false,
    }
}
