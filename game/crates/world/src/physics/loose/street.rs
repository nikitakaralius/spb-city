//! Что предметам, птицам и ткани нужно от улицы и что они ей отвечают.

use std::collections::HashMap;

use render::particles::Puff;
use render::water::Sea;
use shared::city::{Buildings, Road, tile_index_at};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use sound::city::Hit;

use super::PropKind;
use super::survey::WaterState;
use crate::physics::ground::{CityGround, ParkedCars, TramSection, WallSegment};
use crate::physics::rigid::Knock;
use crate::weather::{Gust, Wind};

/// Что висит или лежит на месте, которое выбрала плитка.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpotKind {
    Prop(PropKind),
    /// Бельевая верёвка.
    Laundry,
    /// Растяжка поперёк улицы.
    Banner,
}

impl SpotKind {
    /// По номеру из ответа строителя плиток.
    pub fn from_code(code: u8) -> Option<Self> {
        Some(Self::Prop(match code {
            0 => PropKind::Urn,
            1 => PropKind::Scooter,
            2 => PropKind::Cone,
            3 => PropKind::Chair,
            4 => PropKind::Table,
            5 => PropKind::Ball,
            6 => PropKind::Cardboard,
            7 => PropKind::Bottle,
            8 => PropKind::Mannequin,
            9 => PropKind::Snowman,
            11 => return Some(Self::Laundry),
            12 => return Some(Self::Banner),
            13 => PropKind::Clod,
            15 => PropKind::Goal,
            16 => PropKind::BowlingBall,
            17 => PropKind::Pin,
            _ => return None,
        }))
    }
}

/// Место для предмета на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub kind: SpotKind,
    pub at: [f64; 2],
    pub yaw: f64,
    /// Случайное число места, от 0 до 1.
    pub seed: f64,
}

/// Подробная плитка: места для предметов и стоящие машины.
#[derive(Clone, Debug)]
pub struct PropTile {
    pub index: usize,
    /// Своё число у каждой приехавшей плитки: выгруженная и загруженная снова это уже другая.
    pub arrival: u64,
    pub origin: [f64; 2],
    pub spots: Vec<Spot>,
    pub parked: ParkedCars,
}

/// Номер плитки и её приезд.
pub type TileKey = (usize, u64);

impl PropTile {
    pub fn key(&self) -> TileKey {
        (self.index, self.arrival)
    }

    /// Рядом ли плитка с игроком, `reach` от её середины.
    pub(in crate::physics) fn is_near(&self, [x, y]: [f64; 2], reach: f64) -> bool {
        (self.origin[0] + 250.0 - x).abs() <= reach && (self.origin[1] + 250.0 - y).abs() <= reach
    }
}

/// Парапет набережной: ось, толщина, верх и куда смотрит вода.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbankmentWall {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub thickness: f64,
    pub top: f64,
    pub outward: [f64; 2],
}

impl EmbankmentWall {
    /// Из ответа строителя плиток: по восемь чисел на парапет.
    pub fn unpack(packed: &[f32]) -> Vec<Self> {
        let wall = |numbers: &[f32; 8]| {
            let [x0, y0, x1, y1, thickness, top, out_x, out_y] = numbers.map(f64::from);
            Self { from: [x0, y0], to: [x1, y1], thickness, top, outward: [out_x, out_y] }
        };
        packed.as_chunks::<8>().0.iter().map(wall).collect()
    }
}

/// Город глазами предметов. Координаты карты: x на восток, y на север.
pub trait Street {
    fn tile_of(&self, x: f64, y: f64) -> Option<usize>;
    fn walls(&self, tile: Option<usize>) -> &[WallSegment];
    fn parapets(&self, tile: Option<usize>) -> &[EmbankmentWall];
    fn buildings(&self) -> &Buildings;
    fn is_inside_building(&self, x: f64, y: f64) -> bool;
    fn is_water(&self, x: f64, y: f64) -> bool;
    fn ground(&self, x: f64, y: f64, level: f64) -> Option<f64>;
    fn deck(&self, x: f64, y: f64, level: f64) -> Option<f64>;
    fn roads(&self) -> &[Road];
    /// Номера дорог плитки, в которой точка.
    fn roads_at(&self, x: f64, y: f64) -> &[usize];
    fn wind(&self, x: f64, y: f64, time: f64) -> Gust;
    /// Волна над уровнем воды.
    fn wave(&self, x: f64, y: f64) -> f64;
    fn flow(&self, x: f64, y: f64) -> [f64; 2];
    fn ice_cover(&self, x: f64, y: f64) -> f64;
}

/// Настоящая улица.
pub struct CityStreet<'a> {
    pub ground: &'a CityGround,
    pub parapets: &'a HashMap<usize, Vec<EmbankmentWall>>,
    pub sea: &'a Sea,
    pub wind: &'a Wind,
}

impl Street for CityStreet<'_> {
    fn tile_of(&self, x: f64, y: f64) -> Option<usize> {
        tile_index_at(x, y)
    }

    fn walls(&self, tile: Option<usize>) -> &[WallSegment] {
        self.ground.wall_segments(tile)
    }

    fn parapets(&self, tile: Option<usize>) -> &[EmbankmentWall] {
        tile.and_then(|tile| self.parapets.get(&tile)).map_or(&[], Vec::as_slice)
    }

    fn buildings(&self) -> &Buildings {
        &self.ground.city.buildings
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn is_water(&self, x: f64, y: f64) -> bool {
        self.ground.is_water(x, y)
    }

    fn ground(&self, x: f64, y: f64, level: f64) -> Option<f64> {
        self.ground.height(x, y, level)
    }

    fn deck(&self, x: f64, y: f64, level: f64) -> Option<f64> {
        self.ground.deck_height(x, y, level)
    }

    fn roads(&self) -> &[Road] {
        &self.ground.city.roads
    }

    fn roads_at(&self, x: f64, y: f64) -> &[usize] {
        self.ground.roads_at(x, y)
    }

    fn wind(&self, x: f64, y: f64, time: f64) -> Gust {
        self.wind.sample(x, y, time)
    }

    fn wave(&self, x: f64, y: f64) -> f64 {
        self.sea.height(x, y)
    }

    fn flow(&self, x: f64, y: f64) -> [f64; 2] {
        self.sea.flow(x, y)
    }

    fn ice_cover(&self, x: f64, y: f64) -> f64 {
        self.sea.ice_cover(x, y)
    }
}

/// Игрок глазами предметов.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerBody {
    pub x: f64,
    pub y: f64,
    /// Высота глаз.
    pub eyes: f64,
    pub yaw: f64,
    /// На восток и на север.
    pub velocity: [f64; 2],
    pub is_swimming: bool,
}

/// Прохожий, который стоит или идёт. Сидячие предметы не задевают.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passerby {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub speed: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreetCar {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub speed: f64,
    pub height: f64,
    pub is_bus: bool,
    /// Пустая: от удара сработает сигнализация.
    pub has_alarm: bool,
}

#[derive(Clone, Debug)]
pub struct MovingTram {
    pub sections: Vec<TramSection>,
    pub height: f64,
    pub speed: f64,
    /// Метров до игрока.
    pub distance: f64,
}

/// Улица в этом кадре.
pub struct StreetFrame<'a> {
    pub dt: f64,
    pub time: f64,
    pub mode: PlayerMode,
    /// Показывать ли предметы и во вступлении.
    pub is_intro_shown: bool,
    /// Настройка физики: false проще.
    pub is_rich: bool,
    /// Можно ли в этом кадре переставлять предметы вокруг игрока.
    pub may_rescan: bool,
    /// Уровень воды.
    pub water: f64,
    /// Насколько зима, мокро и ночь: от 0 до 1.
    pub winter: f64,
    pub wetness: f64,
    pub night: f64,
    pub player: PlayerBody,
    pub street: &'a dyn Street,
    pub tiles: &'a [&'a PropTile],
    pub passersby: &'a [Passerby],
    pub cars: &'a [StreetCar],
    pub standing_cars: &'a [StreetCar],
    pub trams: &'a [MovingTram],
    /// Машина игрока, пока он за рулём.
    pub driven: Option<StreetCar>,
}

impl StreetFrame<'_> {
    pub(super) fn water_state(&self) -> WaterState {
        WaterState { level: self.water, is_winter: self.is_winter() }
    }

    pub(super) fn is_winter(&self) -> bool {
        self.winter > 0.5
    }

    pub(super) fn is_near(&self, x: f64, y: f64, radius: f64) -> bool {
        let (dx, dy) = (x - self.player.x, y - self.player.y);
        dx * dx + dy * dy < radius * radius
    }
}

/// Чем звучит предмет.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreetSound {
    Knock(Knock),
    Splash,
    /// Зонт вывернуло ветром.
    Flap,
    Wing,
    AlarmLow,
    AlarmHigh,
}

impl StreetSound {
    /// Звук из набора города. У пластмассы своего нет.
    pub fn hit(self) -> Option<Hit> {
        Some(match self {
            Self::Knock(Knock::Metal) => Hit::Metal,
            Self::Knock(Knock::Glass) => Hit::Glass,
            Self::Knock(Knock::Cardboard) => Hit::Box,
            Self::Knock(Knock::Ball) => Hit::Ball,
            Self::Knock(Knock::Snow) => Hit::Snow,
            Self::Knock(Knock::Plastic) => return None,
            Self::Splash => Hit::Splash,
            Self::Flap => Hit::Flap,
            Self::Wing => Hit::Wing,
            Self::AlarmLow => Hit::AlarmLow,
            Self::AlarmHigh => Hit::AlarmHigh,
        })
    }
}

/// Что написать игроку.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreetNews {
    CarAlarm,
    Goal(u32),
    PinsDown { fallen: usize, total: usize },
    Strike { total: usize },
    SpareDone { total: usize },
    PinsStand,
}

impl StreetNews {
    pub fn text(self) -> String {
        match self {
            Self::CarAlarm => "Сработала сигнализация".into(),
            Self::Goal(1) => "Гол! 1:0 в пользу Петербурга".into(),
            Self::Goal(count) => format!("Гол! {count}:0"),
            Self::PinsDown { fallen, total } => format!("Сбито {fallen} из {total}. Добей шаром остальные"),
            Self::Strike { total } => format!("Страйк! Все {total} одним ударом"),
            Self::SpareDone { total } => format!("Добито! Лежат все {total}"),
            Self::PinsStand => "Кегли снова стоят".into(),
        }
    }
}

/// Что предметы просят показать и сыграть. Порядок тот же, в каком случилось.
#[derive(Clone, Copy, Debug)]
pub enum StreetEvent {
    /// `at`: где на карте, по нему громкость разводится по сторонам.
    Sound {
        sound: StreetSound,
        volume: f64,
        at: [f64; 2],
    },
    /// Возглас прохожих с высотой голоса.
    Cheer(f64),
    Puff(Puff),
    Splash {
        place: Vec3,
        strength: f64,
    },
    News(StreetNews),
    /// Предмет под ногами мешает идти: на столько прибавить к помехе, больше единицы она не бывает.
    Drag(f64),
}
