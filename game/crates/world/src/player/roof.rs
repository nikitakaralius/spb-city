use shared::js::{max, min, or, sin};
use shared::math::length2;
use shared::motion::PlayerMode;

use super::{EYES, GRAVITY, Moment, Player, PlayerEvent, along_look};
use crate::physics::ground::GROUND_HEIGHT;

const WALK_SPEED: f64 = 3.0;
const RUN_SPEED: f64 = 7.5;
const JUMP_SPEED: f64 = 7.4;
const SUBSTEP: f64 = 0.12;
const STEP_UP: f64 = 0.62;
const STEP_UP_IN_AIR: f64 = 1.15;
/// Глубже этого с крыши сами не шагают.
const STEP_DOWN: f64 = 3.3;
/// С такой ступеньки уже падают.
const DROP: f64 = 0.7;

/// Ходьба и прыжки по крышам.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoofWalk {
    /// Упёрся в край крыши.
    pub is_at_edge: bool,
    /// С какой скоростью приземлился в прошлый раз.
    pub hit: f64,
    smooth_eyes: Option<f64>,
}

impl RoofWalk {
    /// Ставит на крышу ногами в эту точку.
    pub(super) fn put(&mut self, player: &mut Player, [x, y, height]: [f64; 3]) {
        player.stand_at(x, y, height);
        player.rise = 0.0;
        player.is_in_air = false;
        player.is_jumping = false;
    }

    fn can_stand(&mut self, player: &Player, moment: &Moment<'_>, [x, y]: [f64; 2], feet: f64) -> bool {
        let Some(surface) = moment.around.roof_height(x, y) else {
            let flies_over = player.is_in_air && player.is_jumping;
            self.is_at_edge |= !flies_over;
            return flies_over;
        };
        if surface > feet + if player.is_in_air { STEP_UP_IN_AIR } else { STEP_UP } {
            return false;
        }
        let is_drop = !player.is_in_air && surface < feet - STEP_DOWN;
        self.is_at_edge |= is_drop;
        !is_drop
    }

    /// `swing`: скорость того, кого несёт крюк или подкат. `true`: сорвался с крыши на улицу.
    fn travel(&mut self, player: &mut Player, moment: &Moment<'_>, [forward, side]: [f64; 2], swing: Option<[f64; 2]>) -> bool {
        let (dt, input) = (moment.dt, moment.input);
        let speed = if input.is_fast { RUN_SPEED } else { WALK_SPEED };
        let step = speed / max(1.0, length2(forward, side)) * dt;
        let [move_x, move_y] = match swing {
            Some(velocity) => velocity.map(|part| part * dt),
            None => along_look(player.yaw, forward, side).map(|part| part * step),
        };
        let steps = max(1.0, (length2(move_x, move_y) / SUBSTEP).ceil());
        let mut feet = player.feet();
        self.is_at_edge = false;
        let mut walked = 0.0;
        for _ in 0..steps as usize {
            let (x, y) = (player.x + move_x / steps, player.y + move_y / steps);
            if self.can_stand(player, moment, [x, y], feet) {
                (player.x, player.y) = (x, y);
                walked += step / steps;
            } else if self.can_stand(player, moment, [x, player.y], feet) {
                player.x = x;
            } else if self.can_stand(player, moment, [player.x, y], feet) {
                player.y = y;
            } else {
                break;
            }
            if !player.is_in_air {
                let under = moment.around.roof_height(player.x, player.y).filter(|&height| height > feet - DROP);
                feet = under.unwrap_or(feet);
            }
        }
        if input.is_up && !player.is_in_air {
            player.rise = JUMP_SPEED;
            player.is_in_air = true;
            player.is_jumping = true;
            player.eye_height += 0.02;
        }
        let landing = moment.around.roof_height(player.x, player.y);
        self.fall_or_stand(player, dt, landing, feet);
        player.ground = landing.unwrap_or(player.ground);
        self.bob(player, dt, or(walked / dt, 0.0));
        landing.is_none() && player.feet() < max(3.0, player.ground - 6.0)
    }

    fn fall_or_stand(&mut self, player: &mut Player, dt: f64, landing: Option<f64>, feet: f64) {
        if !player.is_in_air && landing.unwrap_or(-1.0) >= player.feet() - DROP {
            player.eye_height = feet + EYES;
            player.rise = 0.0;
            return;
        }
        player.is_in_air = true;
        player.rise -= GRAVITY * dt;
        player.eye_height += player.rise * dt;
        let is_down = |&height: &f64| player.feet() <= height && (player.rise <= 0.0 || player.feet() < height - 0.4);
        if let Some(height) = landing.filter(is_down) {
            self.hit = max(0.0, -player.rise);
            player.eye_height = height + EYES;
            player.rise = 0.0;
            player.is_in_air = false;
            player.is_jumping = false;
        }
    }

    fn bob(&mut self, player: &mut Player, dt: f64, speed: f64) {
        if !player.is_in_air {
            player.bob_phase += speed * dt * 1.75;
        }
        let rate = if player.is_in_air { 60.0 } else { 14.0 };
        let eyes = match self.smooth_eyes {
            Some(eyes) if (eyes - player.eye_height).abs() <= 2.0 => eyes + (player.eye_height - eyes) * min(1.0, dt * rate),
            _ => player.eye_height,
        };
        self.smooth_eyes = Some(eyes);
        let bob = if player.is_in_air { 0.0 } else { sin(player.bob_phase).abs() * 0.04 * min(1.0, speed / 3.0) };
        player.camera_height = eyes + bob;
    }

    /// Кадр на крыше. С края можно упасть на улицу.
    pub(super) fn step(&mut self, player: &mut Player, moment: &mut Moment<'_>) {
        let was_in_air = player.is_in_air;
        let (dt, input) = (moment.dt, moment.input);
        let is_running = moment.legs.runs(player, input.is_fast, input.forward);
        let pace = if is_running { 1.0 } else { moment.legs.pace() };
        let swing = moment.legs.roof_carry(dt, player, input.forward, input.side);
        let before = [player.x, player.y];
        moment.input.is_fast = is_running;
        let has_fallen = self.travel(player, moment, [input.forward * pace, input.side * pace], swing);
        player.camera_height -= moment.legs.lowered();
        if has_fallen {
            player.mode = PlayerMode::Walk;
            player.ground = moment.around.ground.height(player.x, player.y, 30.0).unwrap_or(GROUND_HEIGHT);
            player.is_in_air = true;
            moment.say("Вниз вышло быстрее, чем по лестнице");
        } else if was_in_air && !player.is_in_air {
            let velocity = [player.x - before[0], player.y - before[1]].map(|part| if dt == 0.0 { 0.0 } else { part / dt });
            moment.legs.land(player, self.hit, Some(velocity));
            if self.hit > 5.0 {
                moment.events.push(PlayerEvent::Bump(0.25));
            }
        }
    }
}
