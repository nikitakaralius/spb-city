use shared::js::hypot;
use shared::math::Vec3;

use super::Cop;
use super::marksmanship::{CAUSE, WOUND, hit_chance, miss_point, shot_pause};
use crate::net::protocol::PlayerId;
use crate::police::Beat;
use crate::police::suspect::Prey;
use crate::police::wanted::Wanted;

const RANGE: f64 = 90.0;

/// Выстрел полицейского. Точки в осях сцены.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoliceShot {
    /// Номер полицейского.
    pub number: u8,
    pub from: Vec3,
    pub to: Vec3,
    /// Попал в того, в кого целился.
    pub is_lucky: bool,
    /// Другой игрок, в которого стреляли: его ранит его же игра.
    pub rival: Option<PlayerId>,
}

impl Cop {
    pub(super) fn shoot(&mut self, beat: &mut Beat, wanted: &Wanted, prey: &Prey, distance: f64) {
        let from = beat.world.muzzle(self);
        let chest = Vec3::new(prey.x, prey.eyes - 0.35, -prey.y);
        let is_lucky = beat.random.unit() < hit_chance(wanted.level, distance, prey.speed);
        let to = if is_lucky {
            chest
        } else {
            let way = miss_point(chest, self.yaw, beat.random) - from;
            let length = hypot(&[way.x, way.y, way.z]);
            beat.world.strike_town(from, way.map(|value| value / length), RANGE, beat.random)
        };
        let shot = PoliceShot { number: self.number, from, to, is_lucky, rival: prey.id };
        beat.shots.push(shot);
        let away = hypot(&[self.x - beat.player.x, self.y - beat.player.y]);
        beat.world.show_shot(&shot, self, away, beat.random);
        self.kick = 1.0;
        self.cooldown = shot_pause(wanted.level, beat.random);
        if is_lucky && prey.id.is_none() {
            beat.world.hurt_player(WOUND, CAUSE, self.place());
        }
    }
}
