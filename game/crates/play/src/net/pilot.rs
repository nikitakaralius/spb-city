//! Сам игрок глазами остальных.

use shared::js::hypot;
use shared::motion::{PlayerMode, Stance};

use super::Movement;
use super::protocol::{Mode, PlayerId, Weapon};

/// Высота глаз над ногами.
pub const EYES: f64 = 1.72;

/// Параплан над самим игроком.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glider {
    pub is_open: bool,
    /// Насколько раскрыт купол, от 0 до 1.
    pub canopy: f64,
    pub bank: f64,
    /// Скорость вниз и вперёд, м/с.
    pub sink: f64,
    pub speed: f64,
}

/// Место машины, которую ведёт игрок.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarPlace {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

/// Что сети и бою нужно знать о самом игроке в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerView {
    pub mode: PlayerMode,
    pub stance: Stance,
    pub x: f64,
    pub y: f64,
    pub eye_height: f64,
    pub yaw: f64,
    pub pitch: f64,
    /// Летит на истребителе.
    pub is_jet: bool,
    pub car: CarPlace,
    pub glider: Option<Glider>,
}

impl PlayerView {
    /// Что рассказать другим: машина или ноги, режим такой, каким его видят со стороны.
    pub fn movement(&self, weapon: Weapon) -> Movement {
        if self.mode == PlayerMode::Car {
            let CarPlace { x, y, height, yaw } = self.car;
            return Movement { mode: Mode::Car, weapon, x, y, height, yaw, ..Movement::STILL };
        }
        let mode = if self.mode == PlayerMode::Fly && self.is_jet { Mode::Jet } else { self.seen_mode() };
        let &Self { stance, x, y, eye_height, yaw, pitch, .. } = self;
        Movement { mode, stance: stance.into(), weapon, x, y, height: eye_height - EYES, yaw, pitch, ..Movement::STILL }
    }

    fn seen_mode(&self) -> Mode {
        self.mode.seen_in_air(self.glider.map(|glider| glider.is_open)).into()
    }
}

/// Свой игрок со стороны.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pilot {
    pub id: Option<PlayerId>,
    pub place: Movement,
    pub canopy: f64,
    /// Лежит на воздухе: от 0 под куполом до 1 в падении.
    pub prone: f64,
    pub bank: Option<f64>,
    pub sink: f64,
}

const JUMP: f64 = 5.0;
const LONGEST: f64 = 0.1;

/// Ведёт фигуру самого игрока для камеры за спиной.
#[derive(Clone, Debug, Default)]
pub struct PilotWatch {
    last: Option<[f64; 3]>,
}

impl PilotWatch {
    pub fn step(&mut self, player: &PlayerView, id: Option<PlayerId>, dt: f64) -> Pilot {
        let place = [player.x, player.y, player.eye_height - EYES];
        let is_near = |last: &[f64; 3]| hypot(&[place[0] - last[0], place[1] - last[1], place[2] - last[2]]) < JUMP;
        let from = self.last.filter(|last| dt > 0.0 && is_near(last)).unwrap_or(place);
        self.last = Some(place);
        let time = shared::js::or(dt, LONGEST);
        let canopy = player.glider.map_or(1.0, |glider| glider.canopy);
        let [x, y, height] = place;
        let &PlayerView { yaw, pitch, .. } = player;
        let (vx, vy) = ((x - from[0]) / time, (y - from[1]) / time);
        Pilot {
            id,
            place: Movement { mode: player.seen_mode(), x, y, height, yaw, pitch, vx, vy, ..Movement::STILL },
            canopy,
            prone: 1.0 - canopy,
            bank: player.glider.map(|glider| glider.bank),
            sink: player.glider.map_or(0.0, |glider| glider.sink),
        }
    }
}

impl Pilot {
    /// Игрок уже сдвинулся, а кадр ещё не нарисован: фигура летит ровно там, куда смотрит камера.
    pub fn catch_up(&mut self, player: &PlayerView) {
        if self.place.mode.is_in_air() {
            (self.place.x, self.place.y, self.place.height) = (player.x, player.y, player.eye_height - EYES);
        }
    }
}
