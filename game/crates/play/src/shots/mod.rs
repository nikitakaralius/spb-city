//! Что происходит с городом от выстрелов: полёт пули, попадания, пятна крови, тросы.

mod ballistics;
mod impacts;
mod instances;
mod pools;
pub mod ropes;

pub use ballistics::{BodyId, Hit, LooseThing, RANGE, SolidCar, Surface, Trace, is_stone, trace, wall_normal};
pub use impacts::{Blow, Push, Strike, Thud, strike};
pub use instances::{Instance, InstanceLayer};
pub use pools::{PoolLayers, Pools, Spill};
pub use ropes::{Line, RopeLayer};

use render::particles::Puff;
use shared::math::Vec3;
use shared::random::Random;

/// Земля и вода города. Места в осях города.
pub trait Terrain {
    /// Высота опоры под точкой. `below`: искать не выше этой высоты.
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64>;

    fn has_water(&self, x: f64, y: f64) -> bool;

    fn water_level(&self) -> f64;
}

/// Кто этот человек. Номера раздаёт тот, кто ведёт людей.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersonId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    Crowd,
    Scene,
    /// Другой игрок. `is_metal`: самолёт, от пуль летят искры, а не кровь.
    Player {
        is_metal: bool,
    },
}

/// Человек на пути пули.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub id: PersonId,
    pub kind: TargetKind,
    pub x: f64,
    pub z: f64,
    pub bottom: f64,
    pub height: f64,
    /// Уже упал.
    pub is_down: bool,
    /// Пережил эту пулю.
    pub is_grazed: bool,
}

/// Во что может попасть пуля. Точки и направления лучей в осях сцены: y вверх, z = -y карты.
pub trait ShotMap: Terrain {
    /// Высота крыши над точкой карты, не больше нуля: крыши нет.
    fn roof(&self, x: f64, y: f64) -> f64;

    /// Внутри дома или столба, у которых крыша не известна.
    fn is_solid(&self, x: f64, y: f64) -> bool;

    /// Куда точку выталкивают припаркованные машины. Осталась на месте: машин нет.
    fn push_off_cars(&self, x: f64, y: f64) -> [f64; 2];

    /// Машины потока и других игроков.
    fn cars(&self) -> Vec<SolidCar>;

    /// Незакреплённые предметы, которые сейчас на виду.
    fn things(&self) -> Vec<LooseThing>;

    /// Первый человек на луче не дальше `limit` и расстояние до него.
    fn find_person(&self, from: Vec3, dir: Vec3, limit: f64) -> Option<(Target, f64)>;
}

/// Чем город отвечает на попадания. Зовётся в том порядке, в каком всё происходит.
pub trait Aftermath: ShotMap {
    fn emit(&mut self, puff: &Puff);

    /// Всплеск воды.
    fn splash(&mut self, at: Vec3, strength: f64);

    fn sound(&mut self, thud: Thud, loudness: f64);

    fn push(&mut self, body: BodyId, push: Push);

    fn stain(&mut self, spill: Spill, random: &mut dyn Random);

    /// Пуля попала в человека: он падает или шатается.
    fn hit_person(&mut self, target: &Target, dir: Vec3, force: f64, random: &mut dyn Random);

    fn is_down(&self, person: PersonId) -> bool;

    /// Падает не с первой пули.
    fn is_tough(&self, person: PersonId) -> bool;

    /// Отнимает у живучего здоровье. `true`: остался на ногах.
    fn endure(&mut self, person: PersonId, damage: f64) -> bool;

    /// Люди рядом с этим местом сцены разбегаются.
    fn panic(&mut self, at: Vec3);

    /// Кто видел: в кого попали и кто из них остался на ногах.
    fn witness(&mut self, struck: &[PersonId], standing: &[PersonId]);
}
