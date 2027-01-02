use shared::js::{atan2, cos, exp, max, min, sin};
use shared::math::{clamp, lerp};
use std::f64::consts::PI;

use super::spray::Wash;
use crate::player::camera::{Bounce, ease};
use crate::player::{Moment, Player};

/// Точки опоры корпуса на воде: вперёд и вбок.
const PROBES: [[f64; 2]; 4] = [[3.0, 0.0], [-2.8, 0.0], [-0.3, 1.05], [-0.3, -1.05]];
/// Доля подъёма каждой точки, которая качает нос и борта.
const LEVERS: [[f64; 2]; 4] = [[0.052, 0.0], [-0.052, 0.0], [0.0, -0.2], [0.0, 0.2]];
const SUBSTEPS: u32 = 2;

/// Катер на волне.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoatBody {
    pub height: f64,
    pub rise: f64,
    pub pitch: f64,
    pub(super) pitch_speed: f64,
    pub roll: f64,
    pub(super) roll_speed: f64,
    /// Сколько секунд в воздухе.
    pub air_time: f64,
    heading: f64,
    smooth_speed: f64,
    camera: Option<f64>,
    /// Где был в прошлом кадре.
    last: Option<[f64; 2]>,
    jump_pause: f64,
    hit_pause: f64,
    /// Накопленные капли из-под бортов.
    pub(super) spray: f64,
    pub(super) is_wet: [bool; 4],
}

/// Ход корпуса в этом кадре.
#[derive(Clone, Copy, Debug)]
pub(super) struct HullMotion {
    pub sin: f64,
    pub cos: f64,
    pub speed: f64,
    /// Доля глиссирования.
    pub planing: f64,
    pub turn_rate: f64,
}

impl HullMotion {
    /// Точка в осях корпуса на карте.
    pub fn at(&self, player: &Player, ahead: f64, aside: f64) -> [f64; 2] {
        [player.x + self.sin * ahead + self.cos * aside, player.y + self.cos * ahead - self.sin * aside]
    }
}

impl BoatBody {
    fn settle_after_teleport(&mut self, player: &Player, water_level: f64, heading: f64) {
        let is_near = self.last.is_some_and(|[x, y]| (player.x - x).abs() + (player.y - y).abs() <= 25.0);
        if (self.height - water_level).abs() <= 4.0 && (is_near || self.last.is_none()) {
            return;
        }
        self.height = water_level + 0.05;
        (self.rise, self.pitch, self.pitch_speed, self.roll, self.roll_speed) = (0.0, 0.0, 0.0, 0.0, 0.0);
        self.heading = heading;
    }

    /// Качка за кадр. Отвечает, с какой силой ударился днищем.
    fn float(&mut self, player: &Player, moment: &Moment<'_>, hull: &HullMotion) -> f64 {
        let step = moment.dt / f64::from(SUBSTEPS);
        let abs_speed = hull.speed.abs();
        let mut slam = 0.0;
        for _ in 0..SUBSTEPS {
            let (mut heave, mut pitch_torque, mut roll_torque) = (0.0, 0.0, 0.0);
            for (index, [ahead, aside]) in PROBES.into_iter().enumerate() {
                let [x, y] = hull.at(player, ahead, aside);
                let depth = moment.around.water_surface(x, y) - (self.height + ahead * self.pitch - aside * self.roll) + 0.27;
                let is_wet = depth > 0.0;
                if is_wet {
                    let speed = self.rise + ahead * self.pitch_speed - aside * self.roll_speed;
                    let force = clamp(depth, 0.0, 0.9) * 36.3 - speed * if index < 2 { 2.6 } else { 2.0 };
                    heave += force / 4.0;
                    pitch_torque += force * LEVERS[index][0];
                    roll_torque += force * LEVERS[index][1];
                    if !self.is_wet[index] && speed < -1.3 {
                        slam = max(slam, -speed);
                    }
                }
                self.is_wet[index] = is_wet;
            }
            let is_afloat = self.is_wet.contains(&true);
            let on_water = |wet: f64, dry: f64| if is_afloat { wet } else { dry };
            self.air_time = on_water(0.0, self.air_time + step);
            self.rise += (heave - 9.81 + on_water(hull.planing * 1.7, 0.0)) * step;
            let trim =
                clamp(hull.speed * 0.0055, -0.03, 0.03) + hull.planing * 0.04 + clamp((hull.speed - self.smooth_speed) * 0.02, -0.06, 0.07);
            let wanted_pitch = on_water(trim, -0.02);
            let wanted_roll = clamp(hull.turn_rate * abs_speed * 0.036, -0.42, 0.42);
            self.pitch_speed +=
                (pitch_torque + (wanted_pitch - self.pitch) * on_water(13.0, 0.6) - self.pitch_speed * on_water(3.6, 0.3)) * step;
            self.roll_speed +=
                (roll_torque + (wanted_roll - self.roll) * on_water(15.0, 0.4) - self.roll_speed * on_water(3.4, 0.3)) * step;
            self.height += self.rise * step;
            self.pitch = clamp(self.pitch + self.pitch_speed * step, -0.4, 0.45);
            self.roll = clamp(self.roll + self.roll_speed * step, -0.55, 0.55);
        }
        slam
    }

    /// Прыжок с гребня волны. Отвечает, с какой скоростью подбросило.
    fn jump_off_wave(&mut self, player: &Player, moment: &Moment<'_>, hull: &HullMotion) -> Option<f64> {
        self.jump_pause = max(0.0, self.jump_pause - moment.dt);
        if hull.speed <= 8.0 || self.jump_pause != 0.0 || self.air_time != 0.0 {
            return None;
        }
        let surface = |ahead: f64| moment.around.water_surface(player.x + hull.sin * ahead, player.y + hull.cos * ahead);
        let slope = (surface(2.6) - surface(1.3)) / 1.3;
        if slope <= 0.085 {
            return None;
        }
        let jump = min(4.4, 1.0 + hull.speed * slope * 1.5);
        self.rise = max(self.rise, jump);
        self.height += 0.1;
        self.pitch_speed += 0.15 * jump;
        self.jump_pause = 0.9;
        Some(jump)
    }

    fn take_hit(&mut self, player: &mut Player, moment: &mut Moment<'_>, speed: f64) {
        self.hit_pause = 0.5;
        self.pitch_speed -= min(0.9, speed * 0.09);
        self.roll_speed += moment.random.side() * min(0.75, speed * 0.11);
        player.shake = min(0.6, speed * 0.05);
    }

    /// Кадр на волне. `hit`: с какой скоростью ударился о берег или судно.
    pub(super) fn sail(&mut self, player: &mut Player, moment: &mut Moment<'_>, bounce: &mut Bounce, heading: f64, speed: f64, hit: f64) {
        let dt = moment.dt;
        self.settle_after_teleport(player, moment.around.water_level, heading);
        self.last = Some([player.x, player.y]);
        let turned = heading - self.heading;
        self.heading = heading;
        let hull = HullMotion {
            sin: sin(heading),
            cos: cos(heading),
            speed,
            planing: clamp((speed.abs() - 4.0) / 9.0, 0.0, 1.0),
            turn_rate: atan2(sin(turned), cos(turned)) / shared::js::or(dt, 1.0),
        };
        let slam = self.float(player, moment, &hull);
        let jump = self.jump_off_wave(player, moment, &hull);
        let mut wash = Wash { hull: &hull, water_level: moment.around.water_level, events: &mut *moment.events };
        if let Some(jump) = jump.filter(|&jump| jump > 1.8) {
            wash.jump(player, jump);
        }
        self.smooth_speed = lerp(self.smooth_speed, speed, ease(dt, 1.6));
        if slam > 1.3 {
            wash.slam(player, slam);
            bounce.speed -= slam * 0.35;
        }
        if hit > 1.6 && self.hit_pause <= 0.0 {
            wash.hit(player, hit);
            self.take_hit(player, moment, hit);
        }
        self.hit_pause = max(0.0, self.hit_pause - dt);
        self.spray_from_sides(player, moment, &hull);
        bounce.step(dt);
        let eyes = self.height + 1.9 - self.pitch * 1.9;
        let camera = match self.camera {
            Some(camera) if (camera - eyes).abs() < 2.0 => lerp(camera, eyes, 1.0 - exp(-dt * 14.0)),
            _ => eyes,
        };
        self.camera = Some(camera);
        player.eye_height = camera + bounce.offset * 0.6;
        player.camera_height = player.eye_height;
        player.roll = -self.roll * 0.55;
        player.pitch_offset = self.pitch * 0.5;
        player.velocity = [hull.sin * speed, hull.cos * speed];
    }

    /// Поворот модели катера в сцене, по строкам.
    pub fn rotation(&self, heading: f64) -> [f64; 9] {
        let yaw = PI - heading;
        let (cos_y, sin_y) = (cos(yaw), sin(yaw));
        let (cos_p, sin_p) = (cos(-self.pitch), sin(-self.pitch));
        let (cos_r, sin_r) = (cos(self.roll), sin(self.roll));
        [
            cos_y * cos_r + sin_y * sin_p * sin_r,
            -cos_y * sin_r + sin_y * sin_p * cos_r,
            sin_y * cos_p,
            cos_p * sin_r,
            cos_p * cos_r,
            -sin_p,
            -sin_y * cos_r + cos_y * sin_p * sin_r,
            sin_y * sin_r + cos_y * sin_p * cos_r,
            cos_y * cos_p,
        ]
    }
}
