//! Игрок без машины: ходьба, крыши, вода, катер, трамвай, полёт, параплан и переходы между ними.

#![expect(clippy::approx_constant, reason = "шаги поиска вокруг точки записаны как в старой игре")]

mod around;
mod arrival;
mod barriers;
mod boat;
mod camera;
mod climb;
mod colonnade;
mod edge;
mod event;
mod fly;
mod glide;
mod legs;
mod locomotion;
mod momentum;
mod placement;
mod ride;
mod roof;
mod swim;
mod tile_shape;
mod tram;
mod viewpoints;
mod walk;

pub use around::{Around, Streets, roof_height};
pub use arrival::{Arrival, JumpReadiness, PendingJump};
pub use barriers::{Hull, OnParapet, push_out_of_hulls, resolve_parapets};
pub use boat::{Boat, BoatBody, BoatSpot, find_boat_spot, water_place_name};
pub use colonnade::{COLONNADE_CENTER, colonnade_columns};
pub use edge::{CityEdge, edge_slowdown};
pub use event::PlayerEvent;
pub use glide::{Flight, FlightControls, FlightStart, FlightWorld, Glide, Trim, fall_for, trim_for, turn_rate};
pub use legs::{Legs, Running};
pub use locomotion::{Hold, Locomotion};
pub use momentum::{drift, kept_after_landing, run};
pub use placement::{find_clear_ground, find_clear_spot};
pub use ride::{Chase, ChaseView, Place, RideSpot, camera_behind, clear_share};
pub use roof::RoofWalk;
pub use tile_shape::TileShape;
pub use tram::{Salon, TramRide};
pub use viewpoints::{START, VIEWPOINTS, Viewpoint};
pub use walk::Walking;

use shared::motion::PlayerMode;
use shared::random::Random;

/// Глаза стоящего над ногами.
pub const EYES: f64 = 1.72;
/// Куда звать трамвай для поездки из поиска.
pub const TRAM_CALL: [f64; 2] = [1116.0, 150.0];
/// Ускорение падения, м/с².
const GRAVITY: f64 = 18.0;

/// Игрок: x на восток, y на север, высоты в метрах, углы в радианах.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub mode: PlayerMode,
    pub x: f64,
    pub y: f64,
    /// Высота земли под ногами.
    pub ground: f64,
    pub eye_height: f64,
    /// Высота камеры: глаза с приседанием и качкой.
    pub camera_height: f64,
    pub yaw: f64,
    pub pitch: f64,
    /// Крен и наклон камеры от шагов, разгона и качки.
    pub roll: f64,
    pub pitch_offset: f64,
    /// Тряска камеры, затухает сама.
    pub shake: f64,
    /// Скорость вверх.
    pub rise: f64,
    pub velocity: [f64; 2],
    pub is_in_air: bool,
    /// На крыше: в воздухе после прыжка, а не сошёл с края.
    pub is_jumping: bool,
    pub is_swimming: bool,
    pub is_on_ice: bool,
    /// Фаза шагов и гребков.
    pub bob_phase: f64,
    /// Замедление от сбитых предметов, от 0 до 1.
    pub drag: f64,
    /// Прыжок нажат на экране: сработает в следующем кадре ходьбы.
    pub wants_jump: bool,
    /// Пробел был нажат в прошлом кадре.
    pub was_jump_held: bool,
    /// Куда смотрит катер, пусто до первой посадки.
    pub boat_yaw: Option<f64>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            mode: PlayerMode::Intro,
            x: 0.0,
            y: 0.0,
            ground: 0.15,
            eye_height: 1.8,
            camera_height: 1.8,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            pitch_offset: 0.0,
            shake: 0.0,
            rise: 0.0,
            velocity: [0.0; 2],
            is_in_air: false,
            is_jumping: false,
            is_swimming: false,
            is_on_ice: false,
            bob_phase: 0.0,
            drag: 0.0,
            wants_jump: false,
            was_jump_held: false,
            boat_yaw: None,
        }
    }
}

impl Player {
    pub fn feet(&self) -> f64 {
        self.eye_height - EYES
    }

    /// В самолёте или под куполом: клавишами режимов оттуда не выйти.
    pub fn is_carried(&self) -> bool {
        matches!(self.mode, PlayerMode::Plane | PlayerMode::Glide)
    }

    /// Ставит ногами на эту высоту.
    fn stand_at(&mut self, x: f64, y: f64, height: f64) {
        (self.x, self.y, self.ground) = (x, y, height);
        self.eye_height = height + EYES;
        self.camera_height = self.eye_height;
    }
}

/// Что игрок держит нажатым: клавиши вместе с экранным стиком.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Вперёд и назад, обычно от -1 до 1.
    pub forward: f64,
    /// Вправо и влево.
    pub side: f64,
    /// Бег, быстрый полёт, полный ход катера.
    pub is_fast: bool,
    /// Пробел: прыжок или вверх в полёте.
    pub is_up: bool,
    /// Вниз в полёте.
    pub is_down: bool,
}

/// Один кадр движения: время, ввод и всё, что вокруг.
pub struct Moment<'a> {
    pub dt: f64,
    pub input: Input,
    pub around: &'a Around<'a>,
    pub legs: &'a mut dyn Legs,
    pub random: &'a mut dyn Random,
    pub events: &'a mut Vec<PlayerEvent>,
}

impl Moment<'_> {
    fn say(&mut self, text: impl Into<String>) {
        self.events.push(PlayerEvent::Say(text.into()));
    }
}

/// Куда ведёт ввод на карте при таком взгляде.
fn along_look(yaw: f64, forward: f64, side: f64) -> [f64; 2] {
    let (sin, cos) = (shared::js::sin(yaw), shared::js::cos(yaw));
    [sin * forward + cos * side, cos * forward - sin * side]
}
