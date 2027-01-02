use render::particles::Puff;
use shared::js::min;
use shared::math::{Vec3, clamp};
use sound::city::Hit;

use super::hull::{BoatBody, HullMotion};
use crate::player::{Moment, Player, PlayerEvent};

const WATER: [f64; 3] = [0.82, 0.87, 0.9];

/// Брызги и плеск от корпуса.
pub(super) struct Wash<'a> {
    pub hull: &'a HullMotion,
    pub water_level: f64,
    pub events: &'a mut Vec<PlayerEvent>,
}

impl Wash<'_> {
    fn splash(&mut self, player: &Player, ahead: f64, strength: f64) {
        let [x, y] = self.hull.at(player, ahead, 0.0);
        self.events.push(PlayerEvent::Splash { place: Vec3::new(x, self.water_level + 0.1, -y), strength });
    }

    fn sound(&mut self, strength: f64) {
        self.events.push(PlayerEvent::Hit { hit: Hit::Splash, strength });
    }

    pub fn jump(&mut self, player: &Player, speed: f64) {
        self.splash(player, 2.4, 0.35 + speed * 0.1);
        self.sound(0.3 + speed * 0.1);
    }

    pub fn slam(&mut self, player: &Player, speed: f64) {
        let strength = min(1.0, speed / 4.0);
        let HullMotion { sin, cos, speed, .. } = *self.hull;
        for side in [-1.0, 1.0] {
            let [x, y] = self.hull.at(player, 2.2, side);
            self.events.push(PlayerEvent::Puff(Puff {
                count: (10.0 + 16.0 * strength) as usize,
                place: Vec3::new(x, self.water_level + 0.15, -y),
                velocity: Vec3::new(
                    sin * speed * 0.35 + cos * side * 2.8,
                    2.2 + 2.4 * strength,
                    -(cos * speed * 0.35 - sin * side * 2.8),
                ),
                spread: 1.5,
                size: 0.07,
                life: 0.8,
                gravity: 9.8,
                color: WATER,
                alpha: 0.8,
            }));
        }
        self.sound(0.3 + 0.6 * strength);
    }

    pub fn hit(&mut self, player: &Player, speed: f64) {
        self.splash(player, 3.6, min(1.2, speed * 0.09));
        self.events.push(PlayerEvent::Bump(min(1.0, speed * 0.1)));
    }
}

impl BoatBody {
    /// Вода из-под бортов и пена за кормой.
    pub(super) fn spray_from_sides(&mut self, player: &Player, moment: &mut Moment<'_>, hull: &HullMotion) {
        let HullMotion { sin, cos, speed, planing, turn_rate } = *hull;
        let (fast, water_level) = (speed.abs(), moment.around.water_level);
        if fast > 3.0 && (self.is_wet[2] || self.is_wet[3]) {
            self.spray += moment.dt * ((fast - 2.0) * 5.5);
        }
        while self.spray > 1.0 {
            self.spray -= 1.0;
            let side = if moment.random.unit() < 0.5 + clamp(turn_rate * 0.35, -0.3, 0.3) { 1.0 } else { -1.0 };
            let ahead = 1.9 - moment.random.unit() * 1.3 - planing;
            let [x, y] = hull.at(player, ahead, side * 1.02);
            let outwards = side * (1.4 + fast * 0.2);
            moment.events.push(PlayerEvent::Puff(Puff {
                count: 1,
                place: Vec3::new(x, water_level + 0.12, -y),
                velocity: Vec3::new(
                    sin * speed * 0.42 + cos * outwards,
                    1.0 + fast * 0.13,
                    -(cos * speed * 0.42 - sin * outwards),
                ),
                spread: 0.8,
                size: 0.05 + fast * 0.003,
                life: 0.65,
                gravity: 9.8,
                color: WATER,
                alpha: 0.75,
            }));
            if moment.random.unit() < 0.3 {
                let [dx, dy] = [moment.random.unit() - 0.5, moment.random.unit() - 0.5];
                moment.events.push(PlayerEvent::Puff(Puff {
                    count: 1,
                    place: Vec3::new(player.x - sin * 3.8 + cos * dx, water_level + 0.06, -(player.y - cos * 3.8 - sin * dy)),
                    velocity: Vec3::new(-sin * 0.4, 0.5 + fast * 0.05, cos * 0.4),
                    spread: 0.5,
                    size: 0.2,
                    life: 0.9,
                    gravity: 2.5,
                    color: WATER,
                    alpha: 0.25,
                }));
            }
        }
    }
}
