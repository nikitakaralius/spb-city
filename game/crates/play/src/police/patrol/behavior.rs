use std::f64::consts::PI;

use shared::js::{atan2, hypot, max, min, or};
use shared::math::{clamp, wrap_angle};

use super::{Cop, Patrol};
use crate::police::Beat;
use crate::police::suspect::Prey;
use crate::police::wanted::{TRAIL, Wanted};
use crate::police::world::VIEW;

const RUN: f64 = 5.6;
const ADVANCE: f64 = 2.1;
const PATROL: f64 = 1.7;
/// Столько секунд полицейский целится, прежде чем выстрелить.
pub const REACTION: f64 = 0.8;
const OPEN_GROUND: f64 = 14.0;
const ON_THE_SPOT: f64 = 5.0;

impl Patrol {
    pub(super) fn fight(&self, beat: &mut Beat, wanted: &Wanted, cop: &mut Cop, prey: &Prey, distance: f64, dt: f64) {
        let pace = if distance > cop.prefer { ADVANCE } else { 0.0 };
        if pace > 0.0 {
            let is_far = prey.id.is_none() && distance >= OPEN_GROUND;
            let around = is_far.then(|| self.field.toward(beat.world, cop.x, cop.y)).flatten();
            cop.walk(beat.world, around.unwrap_or([prey.x, prey.y]), pace, dt);
        }
        let turn = wrap_angle(atan2(prey.x - cop.x, prey.y - cop.y) - cop.yaw);
        cop.yaw += turn * min(1.0, dt * 9.0);
        (cop.is_aiming, cop.pace) = (true, pace);
        cop.pitch = clamp((atan2(prey.eyes - 0.35 - cop.height - 1.42, distance) * 180.0) / PI, -40.0, 55.0);
        cop.ready += dt;
        cop.cooldown -= dt;
        if cop.ready > REACTION && cop.cooldown <= 0.0 && turn.abs() < 0.2 {
            cop.shoot(beat, wanted, prey, distance);
        }
    }

    /// Бежит туда, где игрока видели последний раз, и ходит вокруг этого места.
    pub(super) fn search(&self, beat: &mut Beat, wanted: &Wanted, cop: &mut Cop, dt: f64) {
        let has_arrived = self.field.distance(cop.x, cop.y) < ON_THE_SPOT;
        let is_reached = |goal: [f64; 2]| hypot(&[goal[0] - cop.x, goal[1] - cop.y]) < 1.5;
        if has_arrived && (cop.goal.is_none_or(is_reached) || cop.stuck > 1.0) {
            cop.goal = self.field.sample(6.0, 22.0, beat.random);
            cop.stuck = 0.0;
        }
        if !has_arrived && wanted.unseen < TRAIL {
            cop.goal = None;
        }
        let target = cop.goal.or_else(|| self.field.toward(beat.world, cop.x, cop.y));
        let pace = if cop.goal.is_some() { PATROL } else { RUN };
        if cop.stuck > 1.5 {
            cop.goal = None;
        }
        cop.stride(beat.world, target, pace, dt);
        cop.ready = max(0.0, cop.ready - dt);
    }

    /// Уходит от игрока. `true`: его можно убрать незаметно.
    pub(super) fn leave(&self, beat: &Beat, cop: &mut Cop, dt: f64) -> bool {
        let (dx, dy) = (cop.x - beat.player.x, cop.y - beat.player.y);
        let length = or(hypot(&[dx, dy]), 1.0);
        if cop.stuck > 1.0 {
            (cop.side, cop.stuck) = (-cop.side, 0.0);
        }
        let away = [cop.x + (dx / length) * 5.0, cop.y + (dy / length) * 5.0];
        cop.stride(beat.world, Some(away), PATROL, dt);
        length > VIEW || !beat.world.is_on_screen(beat.player, cop.place(), cop.height)
    }
}
