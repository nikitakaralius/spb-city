//! Чужое место, в котором едет игрок, например самолёт над городом. И камера за спиной, общая с парапланом.

use shared::js::{cos, max, min, sin};
use shared::math::{length2, length3, lerp, wrap_angle};

use super::camera::ease;
use super::{EYES, Moment, Player};

const PROBE: f64 = 0.4;
/// Ближе к голове камера не подходит.
const NEAREST: f64 = 1.0;
const GAP: f64 = 0.35;
const HEAD: f64 = 1.5;
const DRAW_BACK: f64 = 2.5;

const BEHIND: f64 = 6.0;
const ABOVE: f64 = 2.0;
/// Место прыгнуло дальше: не догонять, а встать сразу.
pub(super) const LEAP: f64 = 50.0;
/// С такой высоты можно прыгать, если место не говорит иначе.
const HIGH: f64 = 100.0;
const FOLLOW: f64 = 12.0;
const TURN: f64 = 3.0;

/// Место в городе: `height` это ноги.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

impl Place {
    fn towards(self, other: Self, share: f64) -> Self {
        Self { x: lerp(self.x, other.x, share), y: lerp(self.y, other.y, share), height: lerp(self.height, other.height, share) }
    }
}

/// Куда смотрит игрок и как далеко отходит камера.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChaseView {
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
    pub up: f64,
}

/// Точка камеры позади места.
pub fn camera_behind(place: Place, view: ChaseView) -> Place {
    let flat = cos(view.pitch) * view.distance;
    Place {
        x: place.x - sin(view.yaw) * flat,
        y: place.y - cos(view.yaw) * flat,
        height: place.height + view.up - sin(view.pitch) * view.distance,
    }
}

/// Какая доля пути от головы до камеры свободна. Стена вокруг самой головы (арка, навес) не считается.
pub fn clear_share(head: Place, camera: Place, is_solid: impl Fn(f64, f64, f64) -> bool) -> f64 {
    let [dx, dy, dz] = [camera.x - head.x, camera.y - head.y, camera.height - head.height];
    let length = (dx * dx + dy * dy + dz * dz).sqrt();
    if length <= NEAREST {
        return 1.0;
    }
    let mut has_been_free = false;
    let mut passed = 0.0;
    while passed < length + PROBE {
        let share = min(1.0, passed / length);
        if !is_solid(head.x + dx * share, head.y + dy * share, head.height + dz * share) {
            has_been_free = true;
        } else if has_been_free {
            return max(NEAREST, passed - PROBE - GAP) / length;
        }
        passed += PROBE;
    }
    if has_been_free { 1.0 } else { NEAREST / length }
}

/// Камера за спиной: перед стеной сразу подходит ближе, потом плавно отходит обратно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chase {
    share: f64,
}

impl Default for Chase {
    fn default() -> Self {
        Self { share: 1.0 }
    }
}

impl Chase {
    /// Точка камеры и её расстояние до головы.
    pub fn step(&mut self, dt: f64, place: Place, view: ChaseView, is_solid: impl Fn(f64, f64, f64) -> bool) -> (Place, f64) {
        let head = Place { height: place.height + HEAD, ..place };
        let wanted = camera_behind(place, view);
        let free = clear_share(head, wanted, is_solid);
        self.share = if free < self.share { free } else { lerp(self.share, free, ease(dt, DRAW_BACK)) };
        (head.towards(wanted, self.share), view.distance * self.share)
    }
}

/// Чужое место в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideSpot {
    pub place: Place,
    pub yaw: f64,
    /// Насколько далеко и высоко камера, пусто: как обычно.
    pub distance: Option<f64>,
    pub up: Option<f64>,
    /// Можно ли прыгнуть, пусто: решает высота.
    pub can_jump: Option<bool>,
}

impl RideSpot {
    pub fn new(place: Place, yaw: f64) -> Self {
        Self { place, yaw, distance: None, up: None, can_jump: None }
    }
}

/// Поездка в чужом месте: игрок стоит в нём, камера сзади.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ride {
    /// За чем следит камера: место сеть присылает неровно.
    anchor: Option<(Place, f64)>,
    chase: Chase,
    pub camera: Place,
    /// Расстояние от камеры до головы.
    pub distance: f64,
    pub can_jump: bool,
}

impl Ride {
    /// Кадр в чужом месте.
    pub(super) fn step(&mut self, player: &mut Player, moment: &Moment<'_>, spot: &RideSpot) {
        let (dt, place) = (moment.dt, spot.place);
        let near = self.anchor.filter(|(anchor, _)| length2(place.x - anchor.x, place.y - anchor.y) <= LEAP);
        let (anchor, yaw) = match near {
            Some((anchor, yaw)) => {
                let turned = wrap_angle(spot.yaw - yaw) * ease(dt, TURN);
                player.yaw += turned;
                (anchor.towards(place, ease(dt, FOLLOW)), yaw + turned)
            }
            None => {
                self.chase = Chase::default();
                player.yaw = spot.yaw;
                (place, spot.yaw)
            }
        };
        self.anchor = Some((anchor, yaw));
        player.stand_at(place.x, place.y, place.height);
        let view =
            ChaseView { yaw: player.yaw, pitch: player.pitch, distance: spot.distance.unwrap_or(BEHIND), up: spot.up.unwrap_or(ABOVE) };
        (self.camera, self.distance) = self.chase.step(dt, anchor, view, |x, y, height| moment.around.is_solid(x, y, height));
        self.can_jump = spot.can_jump.unwrap_or(place.height > HIGH);
    }
}

/// Далеко ли до места: картинка тогда сменится скачком.
pub(super) fn is_far(player: &Player, place: Place) -> bool {
    length3(place.x - player.x, place.y - player.y, place.height + EYES - player.eye_height) > LEAP
}
