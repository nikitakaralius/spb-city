//! Что части игры показывают на экране в этом кадре.
//!
//! Часть кладёт своё в `world.screen.shown` в каждом кадре, в `Part::step` или раньше.
//! После рисования всё забывается: чего не положили снова, то пропадает с экрана.

use std::rc::Rc;

use canvas::Canvas;
use gpu::scene::NodeKey;
use play::battle::BattleView;
use play::car::{Dash, Offer};
use play::health::feet::Stamina;
use play::health::feet::grapple::RopeLine;
use play::health::life::LifeBar;
use play::health::screen::HealthView;
use play::jet::Panel;
use play::kill::KillMark;
use play::net::cabin::SeatPanel;
use play::net::roster::RosterTable;
use play::net::screen::{KillLine, Label};
use play::police::screen::{LifeBar as Wounded, Stars};
use play::weapon::bench::BenchView;
use play::weapon::hud::Hud;
use play::weapon::models::GunModels;
use play::weapon::names::WeaponName;
use play::weapon::search::SearchView;

use super::hud::people::Online;
use super::map::big::Sight;
use super::map::pins::Find;

/// Рисует метки на миникарте: холст с серединой в игроке, точек в метре и радиус, дальше которого метка прижимается к краю.
/// Холст не повёрнут: метки сами учитывают взгляд игрока.
pub type MiniMarks = Box<dyn FnMut(&mut Canvas, f64, f64)>;
/// Рисует метки на карте города.
pub type MapMarks = Box<dyn FnMut(&mut Canvas, &Sight)>;

/// Здоровье и силы игрока.
#[derive(Clone, Debug)]
pub struct Health {
    pub bar: LifeBar,
    /// Насколько видны красные края, от 0 до 1.
    pub redness: f64,
    /// От чего погиб.
    pub death: Option<String>,
    /// `None`: сейчас силы не нужны, например в машине.
    pub stamina: Option<Stamina>,
}

impl Health {
    pub fn of(view: &HealthView, stamina: Option<Stamina>) -> Self {
        Self { bar: view.bar, redness: view.redness, death: view.death.map(str::to_owned), stamina }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    /// От 0 до 1.
    pub level: f64,
    pub is_on: bool,
}

impl Default for Volume {
    fn default() -> Self {
        Self { level: 1.0, is_on: true }
    }
}

#[derive(Default)]
pub struct Shown {
    /// Сцена рук с оружием: она ложится под панели. Часть, которая её строит, сама её не рисует.
    pub gun: Option<NodeKey>,
    pub weapon: Option<Hud>,
    /// Попадание: сколько ещё видно, от 0 до 1, и насмерть ли.
    pub hit: Option<(f64, bool)>,
    pub kill: Option<KillMark>,
    /// Откуда стреляют: поворот и прозрачность.
    pub shots: Vec<(f64, f64)>,
    pub wounded: Vec<Wounded>,
    pub stars: Option<Stars>,
    pub health: Option<Health>,
    pub rope: Option<RopeLine>,
    /// Подпись зацепа: клавиша и метры.
    pub grapple: Option<String>,
    /// Что сделает клавиша действия: сесть в трамвай, спуститься.
    pub action: Option<&'static str>,
    /// Игрок за краем города: предложить вернуться.
    pub is_outside: bool,
    pub dash: Option<Dash>,
    /// Машина застряла: предложить вернуть её на дорогу.
    pub is_car_stuck: bool,
    pub car_offer: Option<Offer>,
    /// Имя машины игрока из гаража.
    pub car: Option<&'static str>,
    pub jet: Option<Panel>,
    /// Из чужого самолёта или вертолёта можно прыгнуть.
    pub can_leave_plane: bool,
    /// Станция или перегон и что под ними.
    pub metro: Option<[String; 2]>,
    pub names: Vec<Label>,
    pub kills: Vec<KillLine>,
    pub online: Option<Online>,
    pub roster: Option<RosterTable>,
    /// Места в машине, своей или ближайшей.
    pub seats: Option<SeatPanel>,
    pub battle: Option<BattleView>,
    /// Кнопка «Завершить матч»: насколько её додержали, от 0 до 1.
    pub finish: Option<f64>,
    /// Игрок победил: карточка итога жёлтая.
    pub is_victory: bool,
    /// Обвес, который сейчас открыт, и чей он.
    pub bench: Option<(WeaponName, BenchView)>,
    pub search: Option<SearchView>,
    /// Модели для рисунков деталей в обвесе и рюкзаке.
    pub models: Option<Rc<GunModels>>,
    /// Находки города для обеих карт.
    pub finds: Vec<Find>,
    pub mini_marks: Vec<MiniMarks>,
    pub map_marks: Vec<MapMarks>,
    pub volume: Option<Volume>,
}
