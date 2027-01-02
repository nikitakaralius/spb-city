//! Что игрок попросил через меню, карту и клавиши. Исполняют части игры.

use play::battle::story::Action;
use play::net::cabin::CabinKey;
use render::settings::Setting;
use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use shared::motion::PlayerMode;

use super::last_walk::LastWalk;
use super::map::addresses::Stand;
use super::map::search::CityEvent;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Войти в город или в бой под этим именем.
    Play(String),
    /// Продолжить прошлую прогулку.
    Return(LastWalk),
    /// Сменить город на бой или обратно.
    Battle(bool),
    Mode(PlayerMode),
    /// Машина из гаража по её имени в `shared::driving::vehicles`.
    Car(&'static str),
    Time(TimeOfDay),
    Weather(WeatherKind),
    /// Включить или выключить дождь.
    Rain,
    Flood,
    /// Развести или свести Дворцовый мост.
    Bridge,
    Event(CityEvent),
    /// Перенестись к находке с этим номером.
    Find(usize),
    /// Перенестись в место, которое нажали на карте. Летевший остаётся в полёте.
    Jump([f64; 2]),
    /// Поставить застрявшую машину на дорогу.
    ReturnToRoad,
    /// Встать пешком и посмотреть.
    Stand(Stand),
    /// Доехать на метро до станции, у которой вход в этом месте.
    Ride {
        name: String,
        at: [f64; 2],
    },
    ToggleSound,
    /// Громкость от 0 до 1.
    Volume(f64),
    /// Запомнить громкость: ползунок отпустили.
    KeepVolume,
    Quality(Option<usize>),
    Setting(Setting, f64),
    ResetSetting(Setting),
    ResetSettings,
    FullScreen,
    /// Кнопка боя.
    Fight(Action),
    /// «Завершить матч» держат или отпустили.
    HoldFinish(bool),
    /// Кнопка мест в машине.
    Cabin(CabinKey),
}
