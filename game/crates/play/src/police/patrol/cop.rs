use std::f64::consts::PI;

use shared::js::atan2;
use shared::people::{Aim, Gait, Pose, aim_pose, walk_pose};
use shared::random::Random;

use crate::net::protocol::PlayerId;
use crate::police::suspect::Fugitive;
use crate::police::wanted::LastSeen;

/// Пеший полицейский.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cop {
    /// Какая фигура его показывает.
    pub slot: usize,
    pub number: u8,
    pub health: f64,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub phase: f64,
    pub pace: f64,
    /// Наклон прицела в градусах.
    pub pitch: f64,
    /// Отдача от 0 до 1.
    pub kick: f64,
    pub is_aiming: bool,
    /// С какого расстояния предпочитает стрелять.
    pub prefer: f64,
    /// Секунд до следующего взгляда.
    pub watch: f64,
    pub has_sight: bool,
    /// Сколько секунд не видит игрока.
    pub lost: f64,
    pub ready: f64,
    pub cooldown: f64,
    pub goal: Option<[f64; 2]>,
    pub stuck: f64,
    pub is_down: bool,
    pub side: f64,
    /// Сколько секунд лежит.
    pub age: f64,
    pub scan: f64,
    /// Другой игрок, за которым гонится.
    pub rival: Option<PlayerId>,
}

impl Cop {
    pub fn new(slot: usize, LastSeen { x, y, height }: LastSeen, player: &Fugitive, random: &mut dyn Random) -> Self {
        Self {
            slot,
            number: slot as u8 + 1,
            health: 100.0,
            x,
            y,
            height,
            yaw: atan2(player.x - x, player.y - y),
            phase: random.unit() * 6.0,
            pace: 0.0,
            pitch: 0.0,
            kick: 0.0,
            is_aiming: false,
            prefer: random.between(8.0, 17.0),
            watch: random.unit() * 0.3,
            has_sight: false,
            lost: f64::INFINITY,
            ready: 0.0,
            cooldown: 0.0,
            goal: None,
            stuck: 0.0,
            is_down: false,
            side: random.side(),
            age: 0.0,
            scan: 0.0,
            rival: None,
        }
    }

    pub fn place(&self) -> [f64; 2] {
        [self.x, self.y]
    }

    /// Как стоит его фигура.
    pub fn pose(&self) -> Pose {
        let gait = Gait { phase: self.phase, pace: self.pace };
        if self.is_aiming { aim_pose(Aim { gait, pitch: self.pitch, kick: self.kick }) } else { walk_pose(gait) }
    }

    /// Наклон прицела в радианах.
    pub fn pitch_radians(&self) -> f64 {
        if self.is_aiming { self.pitch * (PI / 180.0) } else { 0.0 }
    }
}
