use crate::weather::DayState;
use render::weather::Weather;
use shared::js;
use shared::motion::PlayerMode;

pub const NORMAL_WATER_LEVEL: f64 = -2.2;
pub const FLOOD_WATER_LEVEL: f64 = NORMAL_WATER_LEVEL + 4.21;

/// Выше этого вода уже на улицах.
const STREET_LEVEL: f64 = 0.9;

/// Второй выстрел пушки после первого, секунды.
const CANNON_PAUSE: f64 = 1.5;

/// Что наводнение сделало за кадр.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloodNews {
    /// высадить из трамвая, а сам трамвай убрать с улиц
    pub loses_tram: bool,
    /// пересадить в катер
    pub boards_boat: bool,
    /// вода дошла до верха
    pub has_peaked: bool,
    /// вода ушла из-под катера: поставить игрока на землю
    pub is_aground: bool,
    /// второй выстрел пушки
    pub fires_cannon: bool,
}

/// Уровень воды и наводнение 1824 года по кнопке.
#[derive(Clone, Debug)]
pub struct Flood {
    water_level: f64,
    is_flooding: bool,
    was_raining: bool,
    cannon_left: Option<f64>,
}

impl Default for Flood {
    fn default() -> Self {
        Self { water_level: NORMAL_WATER_LEVEL, is_flooding: false, was_raining: false, cannon_left: None }
    }
}

impl Flood {
    /// Вода уже на улицах: так начинают по ссылке.
    pub fn flooded() -> Self {
        Self { water_level: FLOOD_WATER_LEVEL, is_flooding: true, ..Self::default() }
    }

    pub fn water_level(&self) -> f64 {
        self.water_level
    }

    pub fn is_flooding(&self) -> bool {
        self.is_flooding
    }

    /// Вода на улицах: ни пешком, ни на машине.
    pub fn is_on_streets(&self) -> bool {
        self.water_level > STREET_LEVEL
    }

    /// Включает и выключает наводнение вместе с дождём. Отдаёт false, если всё уже так. Первый выстрел пушки за тем, кто включил.
    pub fn set(&mut self, is_on: bool, day: &mut DayState, weather: &mut Weather) -> bool {
        if is_on == self.is_flooding {
            return false;
        }
        self.is_flooding = is_on;
        if is_on {
            self.was_raining = day.is_raining();
            self.cannon_left = Some(CANNON_PAUSE);
            day.set_rain(true, weather);
        } else {
            day.set_rain(self.was_raining, weather);
        }
        true
    }

    /// Вода сразу уходит: игрока зовут туда, где нужна сухая улица.
    pub fn dry(&mut self, day: &mut DayState, weather: &mut Weather) {
        if self.set(false, day, weather) {
            self.water_level = NORMAL_WATER_LEVEL;
        }
    }

    /// Вода сразу там, куда шла: так её видит тот, кто вошёл в общий город.
    pub fn finish(&mut self) {
        self.water_level = if self.is_flooding { FLOOD_WATER_LEVEL } else { NORMAL_WATER_LEVEL };
    }

    /// Двигает воду. `is_over_water`: под игроком река или залив, а не затопленная улица.
    pub fn step(&mut self, dt: f64, mode: PlayerMode, is_over_water: impl FnOnce() -> bool) -> FloodNews {
        let mut news = FloodNews::default();
        if let Some(left) = self.cannon_left {
            let left = left - dt;
            news.fires_cannon = left <= 0.0 && self.is_flooding;
            self.cannon_left = (left > 0.0).then_some(left);
        }
        if self.is_on_streets() {
            news.loses_tram = mode == PlayerMode::Tram;
            news.boards_boat = matches!(mode, PlayerMode::Walk | PlayerMode::Car | PlayerMode::Tram);
        }
        let goal = if self.is_flooding { FLOOD_WATER_LEVEL } else { NORMAL_WATER_LEVEL };
        if self.water_level != goal {
            self.water_level = if goal > self.water_level {
                js::min(goal, self.water_level + dt * 0.34)
            } else {
                js::max(goal, self.water_level - dt * 0.5)
            };
            news.has_peaked = self.water_level == FLOOD_WATER_LEVEL;
            let is_aboard = mode == PlayerMode::Boat || news.boards_boat;
            news.is_aground = self.water_level < 0.7 && !self.is_flooding && is_aboard && !is_over_water();
        }
        news
    }
}

/// Что на пути у катера.
pub trait BoatWaters {
    /// река, канал или залив
    fn is_water(&self, x: f64, y: f64) -> bool;
    fn is_inside_pier(&self, x: f64, y: f64) -> bool;
    /// пристани, корабли и прочее в воде; `is_flood`: катер идёт поверх того, что затоплено
    fn is_blocked(&self, x: f64, y: f64, is_flood: bool) -> bool;
    fn is_inside_building(&self, x: f64, y: f64) -> bool;
    /// высота настила моста, не выше limit
    fn road_deck_height(&self, x: f64, y: f64, limit: f64) -> f64;
    /// место, куда стены вытолкнут круг такого радиуса
    fn push_out_of_walls(&self, x: f64, y: f64, radius: f64) -> [f64; 2];
}

/// Пройдёт ли здесь катер. В наводнение он ходит и по улицам.
pub fn can_boat_be_at(waters: &impl BoatWaters, water_level: f64, x: f64, y: f64) -> bool {
    if water_level < STREET_LEVEL {
        return waters.is_water(x, y) && !waters.is_inside_pier(x, y) && !waters.is_blocked(x, y, false);
    }
    if waters.is_inside_building(x, y) || waters.is_inside_pier(x, y) || waters.is_blocked(x, y, true) {
        return false;
    }
    let deck = waters.road_deck_height(x, y, 30.0);
    let is_under_deck = deck > water_level + 0.4 && deck < water_level + 2.6;
    !is_under_deck && waters.push_out_of_walls(x, y, 0.5) == [x, y]
}
