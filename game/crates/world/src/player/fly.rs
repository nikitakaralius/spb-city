use shared::js::{cos, max, min, sin};
use shared::math::{clamp, lerp};

use super::{Moment, Player};

const HIGHEST: f64 = 3500.0;

/// Кадр свободного полёта: чем выше, тем быстрее. `velocity`: на восток, вверх и на север.
pub(super) fn fly(player: &mut Player, velocity: &mut [f64; 3], moment: &Moment<'_>) {
    let (dt, input, around) = (moment.dt, moment.input, moment.around);
    let (sin_yaw, cos_yaw, cos_pitch) = (sin(player.yaw), cos(player.yaw), cos(player.pitch));
    let speed = if input.is_fast { 4.0 } else { 1.0 } * clamp(player.eye_height * 0.55, 14.0, 260.0);
    let climb = f64::from(u8::from(input.is_up)) - f64::from(u8::from(input.is_down));
    let wanted = [
        (sin_yaw * input.forward * cos_pitch + cos_yaw * input.side) * speed,
        (sin(player.pitch) * input.forward + climb * 0.7) * speed,
        (cos_yaw * input.forward * cos_pitch - sin_yaw * input.side) * speed,
    ];
    let share = min(1.0, dt * 3.5);
    *velocity = [0, 1, 2].map(|axis| lerp(velocity[axis], wanted[axis], share));
    player.x += velocity[0] * dt;
    player.y += velocity[2] * dt;
    player.eye_height += velocity[1] * dt;
    let lowest = if around.ground.is_water(player.x, player.y) { -1.0 } else { 1.7 };
    player.eye_height = clamp(player.eye_height, max(around.water_level + 1.2, lowest), HIGHEST);
    player.camera_height = player.eye_height;
}
