use shared::js::{clamp, cos, hypot, max, pow, sin};
use sound::engines::Mix;

use crate::battle::round::PlanePlace;
use crate::net::pilot::Glider;

const NEAR: f64 = 60.0;
const HEARD: f64 = 1100.0;
const LOUDEST: f64 = 0.2;

/// Чьими ушами слышно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

/// Мотор самолёта: громкость, глухость и сторона по месту слушателя.
pub fn hear_plane(plane: &PlanePlace, listener: &Listener) -> Mix {
    let (dx, dy) = (plane.x - listener.x, plane.y - listener.y);
    let distance = hypot(&[dx, dy, plane.height - listener.height]);
    let share = clamp(1.0 - distance / HEARD, 0.0, 1.0);
    Mix {
        level: LOUDEST * share * NEAR / (NEAR + max(0.0, distance - 20.0)),
        tone: 260.0 + 900.0 * pow(share, 3.0),
        pan: clamp((dx * cos(listener.yaw) - dy * sin(listener.yaw)) / max(NEAR, distance), -0.7, 0.7),
        flap: 0.0,
    }
}

/// Ветер в ушах в полёте: чем быстрее, тем громче и выше. Ткань хлопает, пока купол раскрывается или складывается.
pub fn hear_wind(Glider { speed, sink, canopy, .. }: &Glider) -> Mix {
    let share = clamp(hypot(&[*speed, *sink]) / 22.0, 0.0, 1.3);
    let canopy = clamp(*canopy, 0.0, 1.0);
    Mix { level: 0.05 + 0.24 * pow(share, 1.6), tone: 260.0 + 620.0 * share, flap: 0.88 * canopy * (1.0 - canopy), pan: 0.0 }
}
