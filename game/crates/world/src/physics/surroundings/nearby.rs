use shared::city::City;
use shared::js::{cos, sin};
use shared::math::length2;
use shared::motion::PlayerMode;

use crate::traffic::trams::{StreetTram, TramSection};

const METRO_ENTRANCE: u8 = 4;
const METRO_REACH: f64 = 34.0;
const COLONNADE: [f64; 2] = [-538.5, -552.3];
const COLONNADE_REACH: f64 = 168.0;
const TRAM_HALF_LENGTH: f64 = 9.0;
const TRAM_HALF_WIDTH: f64 = 7.0;

/// Что сделает кнопка действия.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Спуститься с крыши или колоннады.
    Descend,
    LeaveTram,
    /// Сесть в трамвай с этим номером.
    BoardTram(u32),
    Colonnade,
}

impl Action {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Descend => "Вниз",
            Self::LeaveTram => "Выйти",
            Self::BoardTram(_) => "Трамвай",
            Self::Colonnade => "Колоннада",
        }
    }

    /// Кнопка наверху экрана, а не под рукой.
    pub const fn is_on_top(self) -> bool {
        matches!(self, Self::Descend | Self::Colonnade)
    }
}

/// Что игрок может сделать на этом месте.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nearby {
    pub action: Option<Action>,
    /// Станция, у входа которой стоит игрок. Действие важнее метро.
    pub station: Option<String>,
}

impl Nearby {
    pub fn station_label(&self) -> Option<String> {
        self.station.as_ref().map(|station| format!("Метро «{station}»"))
    }
}

/// «Садовая - 2» это второй вход в «Садовую».
pub(crate) fn without_entrance_number(name: &str) -> &str {
    let rest = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let bare = rest.trim_end().strip_suffix('-').filter(|_| rest.len() < name.len());
    bare.map_or(name, str::trim_end)
}

fn station_near(city: &City, [x, y]: [f64; 2]) -> Option<String> {
    let entrances = city.street_nodes.iter().filter(|node| node.kind == METRO_ENTRANCE && node.value != 0);
    let mut nearest = METRO_REACH;
    let mut station = None;
    for entrance in entrances {
        let distance = length2(entrance.x - x, entrance.y - y);
        if distance < nearest {
            nearest = distance;
            station = Some(without_entrance_number(city.name(entrance.value as usize)).to_owned());
        }
    }
    station
}

fn is_beside(section: &TramSection, [x, y]: [f64; 2]) -> bool {
    let (dx, dy, s, c) = (x - section.x, y - section.y, sin(section.yaw), cos(section.yaw));
    (dx * s + dy * c).abs() < TRAM_HALF_LENGTH && (dx * c - dy * s).abs() < TRAM_HALF_WIDTH
}

/// Ищет рядом метро, трамвай и колоннаду. `has_sights`: бой закрывает и метро, и колоннаду. Трамваев в наводнение нет.
pub fn look_nearby(city: &City, trams: &[StreetTram], mode: PlayerMode, at: [f64; 2], has_sights: bool, is_flooded: bool) -> Nearby {
    let is_walking = mode == PlayerMode::Walk;
    let tram_beside = || {
        let is_near = |tram: &&StreetTram| tram.place.is_some_and(|place| place.sections.iter().any(|section| is_beside(section, at)));
        trams.iter().rfind(is_near).filter(|_| is_walking && !is_flooded)
    };
    let is_near_colonnade = || has_sights && is_walking && length2(at[0] - COLONNADE[0], at[1] - COLONNADE[1]) < COLONNADE_REACH;
    let action = match mode {
        PlayerMode::Roof | PlayerMode::Top => Some(Action::Descend),
        PlayerMode::Tram => Some(Action::LeaveTram),
        _ => tram_beside().map(|tram| Action::BoardTram(tram.id)).or_else(|| is_near_colonnade().then_some(Action::Colonnade)),
    };
    let station = if action.is_none() && is_walking && has_sights { station_near(city, at) } else { None };
    Nearby { action, station }
}
