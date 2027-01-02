use render::particles::Puff;
use shared::js::{cos, exp, max, min, round, sin};
use shared::math::{Vec3, length2};
use sound::city::Hit;
use std::f64::consts::PI;

use super::barriers::push_out_of_hulls;
use super::climb::{find_climb_spot, find_stairs};
use super::walk::Walking;
use super::{Moment, Player, PlayerEvent, along_look};

const DROPS: [f64; 3] = [0.82, 0.87, 0.9];
/// Лёд чуть выше воды.
const ICE: f64 = 0.05;

impl Walking {
    /// Падение в воду: всплеск, подсказка про ближайший спуск.
    pub(super) fn fall_into_water(&mut self, player: &mut Player, moment: &mut Moment<'_>) {
        let around = moment.around;
        let [vx, vy] = self.velocity;
        let fall = -player.rise;
        player.is_swimming = true;
        player.is_in_air = false;
        moment.events.push(PlayerEvent::Splash {
            place: Vec3::new(player.x + vx * 0.05, around.wave(player.x, player.y), -player.y - vy * 0.05),
            strength: min(1.6, 0.5 + fall * 0.1),
        });
        moment.events.push(PlayerEvent::Hit { hit: Hit::Splash, strength: 1.0 });
        player.rise = -min(4.6, fall * 0.5);
        self.velocity = [vx * 0.35, vy * 0.35];
        self.drip_timer = 6.0;
        self.last = Some([player.x, player.y]);
        if let Some(stairs) = find_stairs(around, [player.x, player.y], 160.0).filter(|_| !around.is_frozen()) {
            moment.say(format!("До спуска {} м", round(stairs.distance)));
        }
    }

    fn float(&mut self, player: &mut Player, moment: &Moment<'_>, surface: f64, direction: [f64; 2]) {
        let dt = moment.dt;
        let flow = moment.around.sea.flow(player.x, player.y);
        let speed = if moment.input.is_fast { 2.5 } else { 1.5 };
        let blend = 1.0 - exp(-dt * 1.5);
        for axis in 0..2 {
            self.velocity[axis] += (direction[axis] * speed + flow[axis] * 0.45 - self.velocity[axis]) * blend;
        }
        player.rise += ((surface + 0.3 - player.eye_height) * 13.0 - player.rise * 2.6) * dt;
        player.eye_height += player.rise * dt;
        if player.eye_height < surface + 0.24 {
            player.eye_height = surface + 0.24;
            player.rise = max(0.0, player.rise);
        }
    }

    /// Двигает пловца. `true`: он лёг на край льда.
    fn paddle(&mut self, player: &mut Player, moment: &mut Moment<'_>) -> bool {
        let (dt, around, [vx, vy]) = (moment.dt, moment.around, self.velocity);
        let hulls = around.hulls_near([player.x, player.y]);
        let [x, y] = push_out_of_hulls(&hulls, [player.x + vx * dt, player.y + vy * dt], 0.45);
        let is_ice_ahead = around.is_on_ice(x + vx * 0.25, y + vy * 0.25);
        if is_ice_ahead && self.jump_buffer > 0.0 {
            self.jump_buffer = 0.0;
            let speed = shared::js::or(length2(vx, vy), 1.0);
            moment.say("На льду. Лучше лечь и не шевелиться");
            self.start_climb(player, around, [x + vx / speed * 1.1, y + vy / speed * 1.1], 0.9, Some(around.water_level + ICE));
            return true;
        }
        let ground = around.ground;
        if !is_ice_ahead && ground.is_water(x + vx * 0.12, y + vy * 0.12) && !ground.piers.contains(x, y) {
            (player.x, player.y) = (x, y);
        } else {
            self.velocity = [vx * -0.2, vy * -0.2];
        }
        false
    }

    fn splash_stroke(&mut self, player: &Player, moment: &mut Moment<'_>, surface: f64, effort: f64) {
        let stroke = (player.bob_phase / PI).floor() as i64;
        if effort <= 0.1 || self.last_stroke == Some(stroke) {
            return;
        }
        self.last_stroke = Some(stroke);
        let hand = if stroke & 1 != 0 { 0.42 } else { -0.42 };
        let [dx, dy] = along_look(player.yaw, 0.7, hand);
        moment.events.push(PlayerEvent::Puff(Puff {
            count: 6,
            place: Vec3::new(player.x + dx, surface + 0.02, -(player.y + dy)),
            velocity: Vec3::new(0.0, 0.9, 0.0),
            spread: 0.8,
            size: 0.035,
            life: 0.5,
            gravity: 9.8,
            color: DROPS,
            alpha: 0.8,
        }));
        moment.events.push(PlayerEvent::Hit { hit: Hit::Splash, strength: 0.16 });
    }

    fn climb_out(&mut self, player: &mut Player, moment: &mut Moment<'_>) {
        let (around, at) = (moment.around, [player.x, player.y]);
        if let Some(stairs) = find_stairs(around, at, 4.6) {
            self.start_climb(player, around, stairs.landing, 1.1, None);
            moment.say("Вот и гранитный спуск");
        } else if self.jump_buffer > 0.0 {
            self.jump_buffer = 0.0;
            match find_climb_spot(around, at) {
                Some(spot) => self.start_climb(player, around, spot, 1.25, None),
                None => player.rise += 1.1,
            }
        }
    }

    /// Кадр в воде: течение, волна, гребки, выход на лёд, спуск или стенку.
    pub(super) fn swim(&mut self, player: &mut Player, moment: &mut Moment<'_>, direction: [f64; 2]) {
        let (dt, around) = (moment.dt, moment.around);
        if around.is_on_ice(player.x, player.y) {
            moment.say("Вода замёрзла. Можно вставать");
            self.start_climb(player, around, [player.x, player.y], 0.8, Some(around.water_level + ICE));
            return;
        }
        let surface = around.water_surface(player.x, player.y);
        self.float(player, moment, surface, direction);
        if self.paddle(player, moment) {
            return;
        }
        let effort = length2(direction[0], direction[1]);
        player.bob_phase += dt * if effort > 0.1 { 3.1 } else { 1.2 };
        player.ground = around.water_level;
        let wave = sin(player.bob_phase);
        player.camera_height = max(surface + 0.23, player.eye_height + wave * 0.035);
        player.roll = wave * if effort > 0.1 { 0.028 } else { 0.012 };
        player.pitch_offset = cos(player.bob_phase * 2.0) * 0.012;
        player.velocity = self.velocity;
        self.splash_stroke(player, moment, surface, effort);
        self.last = Some([player.x, player.y]);
        if !around.ground.is_water(player.x, player.y) && around.water_level < 0.0 {
            player.is_swimming = false;
            return;
        }
        self.climb_out(player, moment);
    }
}
