//! Что показать про полицию: звёзды, полоски здоровья, точки на карте и дуга «откуда попали». Рисует `app`.

use indexmap::IndexMap;
use shared::js::{atan2, hypot, max, min};
use shared::math::{Vec3, clamp, wrap_angle};
use shared::view::{CameraMatrices, MapPlace};

use super::Beat;
use super::wanted::{HIGHEST, Wanted};
use super::world::EYES;

/// Звёзды розыска.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stars {
    pub level: usize,
    /// Звёзды от этой и дальше зажглись последними.
    pub fresh_from: usize,
    /// Полиция потеряла игрока, звёзды мигают.
    pub is_lost: bool,
}

impl Stars {
    pub fn show(&mut self, wanted: &Wanted) {
        self.is_lost = wanted.is_lost();
        if wanted.level != self.level {
            (self.fresh_from, self.level) = (self.level, wanted.level);
        }
    }

    /// Горит ли звезда и зажглась ли она только что.
    pub fn star(&self, index: usize) -> (bool, bool) {
        (index < self.level, index >= self.fresh_from && index < self.level)
    }

    /// Подпись для тех, кто слушает экран.
    pub fn label(&self) -> String {
        if self.level == 0 { String::new() } else { format!("Розыск: {} из {HIGHEST}", self.level) }
    }
}

/// Дуга у прицела: показывает, откуда попали в игрока, и гаснет за секунду.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShotArrow {
    source: [f64; 2],
    pain: f64,
}

impl ShotArrow {
    pub fn struck(&mut self, from: [f64; 2]) {
        (self.source, self.pain) = (from, 1.0);
    }

    pub fn step(&mut self, dt: f64) {
        self.pain = max(0.0, self.pain - dt);
    }

    /// Поворот дуги по часовой стрелке и её непрозрачность.
    pub fn look(&self, player: [f64; 2], yaw: f64) -> Option<(f64, f64)> {
        let turn = wrap_angle(atan2(self.source[0] - player[0], self.source[1] - player[1]) - yaw);
        (self.pain > 0.0).then(|| (turn, min(1.0, self.pain * 2.0)))
    }
}

const BARS: usize = 8;
const BAR_FAR: f64 = 60.0;
const LOOK_EVERY: f64 = 200.0;
const ABOVE: f64 = 1.95;
const FULL_SIZE: f64 = 12.0;

/// Полицейский, свой или чужой, над которым может быть полоска.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarOwner {
    pub id: u32,
    pub health: f64,
    pub is_driving: bool,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

/// Полоска здоровья: место на экране от 0 до 1, здоровье и размер.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LifeBar {
    pub at: [f64; 2],
    pub health: f64,
    pub scale: f64,
}

/// Полоски здоровья над ранеными полицейскими. Сквозь дома не видны.
#[derive(Clone, Debug, Default)]
pub struct LifeBars {
    /// Когда смотрели на полицейского и видно ли его.
    looks: IndexMap<u32, (f64, bool)>,
}

impl LifeBars {
    /// `now`: миллисекунды.
    pub fn show(&mut self, beat: &Beat, camera: &CameraMatrices, cops: &[BarOwner], now: f64) -> Vec<LifeBar> {
        let wounded = || cops.iter().filter(|cop| !cop.is_driving && cop.health > 0.0 && cop.health < 100.0);
        let look = |cop: &BarOwner| {
            let last = self.looks.get(&cop.id).copied().filter(|(at, _)| now - at < LOOK_EVERY);
            last.unwrap_or_else(|| (now, beat.world.sees_player(beat.player, [cop.x, cop.y], cop.height + EYES, BAR_FAR)))
        };
        let looks: IndexMap<u32, (f64, bool)> = wounded().map(|cop| (cop.id, look(cop))).collect();
        let mut bars: Vec<(f64, LifeBar)> = wounded()
            .filter(|cop| looks[&cop.id].1)
            .filter_map(|cop| {
                let at = camera.project(Vec3::new(cop.x, cop.height + ABOVE, -cop.y))?;
                let distance = hypot(&[cop.x - beat.player.x, cop.y - beat.player.y]);
                Some((distance, LifeBar { at, health: cop.health, scale: clamp(FULL_SIZE / distance, 0.4, 1.0) }))
            })
            .collect();
        self.looks = looks;
        bars.sort_by(|one, two| one.0.total_cmp(&two.0));
        bars.into_iter().take(BARS).map(|(_, bar)| bar).collect()
    }
}

/// Радиус точки пешего на миникарте.
pub const MAP_DOT: f64 = 9.0;

/// Отметка полиции на карте: у машины есть поворот треугольника.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoliceMark {
    pub at: [f64; 2],
    pub turn: Option<f64>,
}

/// Где сейчас полиция вокруг игрока: место в городе и курс у машины.
#[derive(Clone, Debug, PartialEq)]
pub struct PoliceOnMap {
    player: [f64; 3],
    places: Vec<([f64; 2], Option<f64>)>,
}

impl PoliceOnMap {
    /// Отметки в точках от середины карты. Далёкие прижаты к краю.
    pub fn marks(&self, scale: f64, edge: f64) -> Vec<PoliceMark> {
        let [x, y, yaw] = self.player;
        let map = MapPlace::new([x, y], yaw, scale, edge);
        self.places.iter().map(|&(at, turn)| PoliceMark { at: map.place(at), turn: turn.map(|turn| turn - yaw) }).collect()
    }
}

impl super::Police {
    pub fn on_map(&self, beat: &Beat) -> PoliceOnMap {
        let cops = self.patrol.alive().map(|cop| (cop.place(), None));
        let cars = self.chase.units().iter().filter_map(|unit| {
            let car = beat.world.car(unit.car)?;
            Some((car.place(), Some(car.motion.yaw)))
        });
        PoliceOnMap { player: [beat.player.x, beat.player.y, beat.player.yaw], places: cops.chain(cars).collect() }
    }
}
