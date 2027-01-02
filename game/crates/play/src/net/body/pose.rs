use std::f64::consts::PI;

use shared::js::{cos, sin};
use shared::math::lerp;
use shared::people::Pose;

use super::arms::{Held, hold_of, hold_weapon, swing_arms};
use super::legs::{Lowness, bend_leg, plan_legs, settle};
use super::motion::{Body, course_of};
use crate::weapon::names::WeaponName;

/// Что живой делает, кроме движения.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stand {
    pub weapon: Option<WeaponName>,
    /// Взгляд вверх, в градусах.
    pub pitch: f64,
    pub kick: f64,
    pub low: Lowness,
}

const DEGREES: f64 = 180.0 / PI;
const TAU: f64 = PI * 2.0;

/// Наклон корпуса, в градусах.
mod leaning {
    pub const ARMED: f64 = 7.0;
    pub const WALK: f64 = 2.0;
    pub const RUN: f64 = 9.0;
    pub const SPRINT: f64 = 7.0;
    pub const CROUCH: f64 = 24.0;
    pub const SLIDE: f64 = -27.0;
    pub const AHEAD: f64 = 1.9;
    pub const ASIDE: f64 = 1.7;
}

/// Поза живого и оружие в его руках. Фигура при этом повёрнута по тазу: взгляд плюс `body.turn`.
pub fn body_pose(body: &Body, Stand { weapon, pitch, kick, low }: Stand) -> (Pose, Option<Held>) {
    let &Body { phase, going, running, ready, turn, air, hurt, time, .. } = body;
    let Lowness { crouched, sliding, .. } = low;
    let course = if body.pace > 0.05 { course_of(body, body.yaw) - turn } else { 0.0 };
    let (feet, hips) = plan_legs(body, course, low);
    let (feet, hips) = settle(feet, hips);
    let ((left_leg, left_knee), (right_leg, right_knee)) = (bend_leg(feet[0], 1.0, hips), bend_leg(feet[1], -1.0, hips));

    let forward = if body.backing { -0.35 } else { cos(course_of(body, body.yaw)) };
    let breath = sin(time * 1.7) * (1.0 - going);
    let aiming = if weapon.is_some() { leaning::ARMED * ready } else { 0.0 };
    let upright = aiming
        + leaning::WALK * going
        + forward * running * (leaning::RUN + leaning::SPRINT * (1.0 - ready))
        + body.lean_ahead * leaning::AHEAD
        + breath * 0.8
        + cos(phase * TAU * 2.0) * going * 1.4;
    let lean =
        lerp(lerp(upright, upright * 0.4 + leaning::CROUCH, crouched), leaning::SLIDE, sliding) - pitch * 0.3 + body.dip * 70.0 + 6.0 * air
            - hurt * 13.0;
    let blade = weapon.map_or(0.0, |weapon| hold_of(weapon).blade * ready);
    let counter = cos(phase * TAU) * going * if weapon.is_some() { lerp(8.0, 3.0, ready) } else { lerp(6.0, 11.0, running) };
    let twist = blade + counter + hurt * 9.0;
    let roll = body.lean_aside * leaning::ASIDE + sin(phase * TAU) * going * 1.2 * running;

    let hands = weapon.map(|weapon| hold_weapon(weapon, body, [lean, twist, roll], pitch, kick));
    let arms = match &hands {
        Some(hands) => Pose { left_grip: Some(hands.left), right_grip: Some(hands.right), ..Pose::default() },
        None => swing_arms(body, lean),
    };
    let pose = Pose {
        free: Some(true),
        dy: Some(-hips.drop),
        pelvis_shift: Some(hips.shift),
        pelvis_yaw: Some(hips.yaw),
        pelvis_roll: Some(hips.roll),
        torso: Some([lean, twist - turn * DEGREES, roll]),
        head: Some([-pitch - lean + 3.0, -twist, if weapon.is_some() { 6.0 * ready - roll * 0.6 } else { -roll * 0.6 }]),
        left_leg: Some(left_leg),
        right_leg: Some(right_leg),
        left_knee: Some(left_knee),
        right_knee: Some(right_knee),
        left_foot: Some(feet[0].toe),
        right_foot: Some(feet[1].toe),
        ..arms
    };
    (pose, hands.map(|hands| hands.held))
}
