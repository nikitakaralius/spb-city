use shared::js::{hypot, min};
use shared::motion::PlayerMode;

use super::wanted::LastSeen;
use crate::net::protocol::PlayerId;

const TOP_SPEED: f64 = 30.0;

/// Машина, которую ведёт игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FugitiveCar {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub speed: f64,
    pub side_speed: f64,
}

/// Игрок глазами полиции.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fugitive {
    pub mode: PlayerMode,
    pub x: f64,
    pub y: f64,
    /// Высота опоры под ним.
    pub ground: f64,
    /// Высота глаз: у того, кто пригнулся, ниже.
    pub eyes: f64,
    pub yaw: f64,
    pub car: FugitiveCar,
}

impl Fugitive {
    pub fn is_driving(&self) -> bool {
        self.mode == PlayerMode::Car
    }

    /// Гонятся за пешим и за водителем, а за лётчиком или гребцом нет.
    pub fn can_be_chased(&self) -> bool {
        matches!(self.mode, PlayerMode::Walk | PlayerMode::Roof | PlayerMode::Top | PlayerMode::Car)
    }

    pub fn spot(&self) -> LastSeen {
        LastSeen { x: self.x, y: self.y, height: self.ground }
    }
}

/// В кого стреляет полиция.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prey {
    /// Есть только у другого игрока.
    pub id: Option<PlayerId>,
    pub x: f64,
    pub y: f64,
    /// Высота глаз.
    pub eyes: f64,
    pub speed: f64,
}

/// Следит, как быстро движется игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Suspect {
    x: f64,
    y: f64,
    pub speed: f64,
}

impl Suspect {
    pub fn measure(&mut self, player: &Fugitive, dt: f64) {
        let speed = min(TOP_SPEED, hypot(&[player.x - self.x, player.y - self.y]) / dt);
        (self.x, self.y) = (player.x, player.y);
        self.speed += (speed - self.speed) * min(1.0, dt * 5.0);
    }

    pub fn prey(&self, player: &Fugitive) -> Prey {
        Prey { id: None, x: player.x, y: player.y, eyes: player.eyes, speed: self.speed }
    }
}
