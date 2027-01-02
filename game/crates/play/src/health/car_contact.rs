use shared::js::{cos, sin};

use super::PlayerBody;
use crate::net::pilot::EYES;

/// Едущая, стоящая или чужая машина.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassingCar {
    /// Отличает машину от остальных из кадра в кадр.
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub velocity: [f64; 2],
    pub is_bus: bool,
}

struct Size {
    length: f64,
    width: f64,
    height: f64,
}

const NEARBY: f64 = 12.0;
const BODY: f64 = 0.3;
const CAR: Size = Size { length: 2.2, width: 0.95, height: 1.4 };
const BUS: Size = Size { length: 5.9, width: 1.3, height: 3.0 };

impl PassingCar {
    /// Машина, про которую известны только скорость и курс.
    pub fn along(yaw: f64, speed: f64) -> [f64; 2] {
        [sin(yaw) * speed, cos(yaw) * speed]
    }

    pub fn touches(&self, player: &PlayerBody) -> bool {
        let Size { length, width, height } = if self.is_bus { BUS } else { CAR };
        let (dx, dy) = (player.x - self.x, player.y - self.y);
        if dx.abs() + dy.abs() > NEARBY || (player.eye_height - EYES - self.height).abs() > height {
            return false;
        }
        let (s, c) = (sin(self.yaw), cos(self.yaw));
        (dx * s + dy * c).abs() < length + BODY && (dx * c - dy * s).abs() < width + BODY
    }
}
