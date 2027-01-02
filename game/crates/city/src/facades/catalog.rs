//! Обмеренные фасады: что записано в `client/src/engine/worker/facades`.

use std::collections::HashMap;

use serde::Deserialize;
use shared::geometry::Rgb;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum PortalShape {
    /// Ворота, проезда насквозь нет.
    Gate,
    Segment,
    Round,
    Flat,
}

/// Ворота или проезд: у какой оси окон и какой формы.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct Portal {
    pub axis: f64,
    pub shape: PortalShape,
}

impl Portal {
    pub fn is_gate(self) -> bool {
        self.shape == PortalShape::Gate
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Surface {
    #[default]
    Render,
    Plaster,
    Brick,
    Rusticated,
    Stone,
    Wood,
}

/// Рисунок фасада: у домов с именем архитектора свой.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Pattern {
    #[serde(alias = "vo3-entry", alias = "transverse")]
    Plain,
    Entrance,
    Laboratory,
    Makovkina,
    Trambitsky,
    Zadler,
    Knoll,
    Voevodsky,
    Gedike,
    Krakau,
    Geschwend,
    Semenov,
    Orphanage,
    Radus,
    Vrevsky,
    Dolgopolov,
    Wunderlich,
    Savinsky,
    ArtNouveau,
    Eclectic,
    StalinistNeoclassicism,
    Kudryavtsev,
    Bremme,
    Pallizen,
    Derviz,
    Petrov,
    Shirvindt,
    Baryshev,
    Mansion,
    Press,
    Reichel,
    Voronin,
    Eremeev,
    Corner,
    Factory,
    #[serde(rename = "vo9-plain", alias = "vo9-ocean", alias = "vo9-winter")]
    EastPlain,
    #[serde(rename = "vo9-strauss")]
    Strauss,
    #[serde(rename = "vo9-gate")]
    EastGate,
    #[serde(rename = "vo9-ott")]
    Ott,
    #[serde(rename = "vo9-arts")]
    Arts,
    #[serde(rename = "vo9-bryullov")]
    Bryullov,
    #[serde(rename = "vo9-museum")]
    Museum,
    #[serde(rename = "vo9-library")]
    Library,
    #[serde(rename = "vo9-keys")]
    Keys,
    #[serde(rename = "vo9-bays")]
    Bays,
    #[serde(rename = "vo9-arcade")]
    Arcade,
    #[serde(rename = "vo9-stores")]
    Stores,
    #[serde(rename = "vo9-academy")]
    Academy,
    #[serde(rename = "vo9-customs")]
    Customs,
    #[serde(rename = "vo9-cadets")]
    Cadets,
}

/// Украшение над карнизом.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Crown {
    Bow,
    Paired,
    Pediment,
    Gable,
    Attic,
}

/// Дома западных линий.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum WestStyle {
    Solid,
    University,
    Kollan,
    Demidov,
    Frank,
    School,
    BorhovCorner,
    Borhov,
    Kamskaya,
}

/// Дома у Гавани.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum HarbourStyle {
    Plain,
    Brick,
    Classic,
    Cornice,
    End,
    Tall,
    Nouveau,
    Tiles,
    Ribbon,
    Modern,
    Colour,
    Retail,
    Industrial,
    Cladding,
    Bay,
    Podium,
}

/// Чья дверь.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Door {
    Staircase,
    Yes,
    Shop,
    Main,
    Service,
}

/// Рядовой дом, обмеренный с улицы.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct StreetStyle {
    /// Двери по номеру оси.
    #[serde(rename = "kind")]
    pub doors: HashMap<usize, Door>,
    /// Где ворота, в долях ширины.
    pub gate: Option<f64>,
    /// Где таблички, в долях ширины.
    pub plaques: Vec<f64>,
    #[serde(rename = "narrow")]
    pub is_narrow: bool,
    pub harbour: Option<HarbourStyle>,
    #[serde(default, rename = "north")]
    pub is_north: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(from = "BalconyNumbers")]
pub(super) struct Balcony {
    /// Ось окон, может попасть между осями.
    pub axis: f64,
    pub floor: usize,
    /// Во сколько раз шире обычного.
    pub scale: f64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum BalconyNumbers {
    Scaled(f64, usize, f64),
    Usual(f64, usize),
}

impl From<BalconyNumbers> for Balcony {
    fn from(numbers: BalconyNumbers) -> Self {
        match numbers {
            BalconyNumbers::Scaled(axis, floor, scale) => Self { axis, floor, scale },
            BalconyNumbers::Usual(axis, floor) => Self { axis, floor, scale: 1.0 },
        }
    }
}

/// Этаж, на который ложится лепнина: низ и верх окна, предел и номер ряда мест.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct TrimTier {
    pub sill: f64,
    pub head: f64,
    pub limit: f64,
    pub row: usize,
}

/// Обмеренный дом. Доли `x` и `y` от ширины и высоты фасада.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct FacadeHouse {
    pub address: String,
    /// Концы фасада на карте.
    pub front: [[f64; 2]; 2],
    pub portal: Portal,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub surface: Surface,
    pub pattern: Pattern,
    pub trim: Rgb,
    pub wall: Rgb,
    pub base: Rgb,
    #[serde(default)]
    pub doors: Vec<usize>,
    pub balconies: Vec<Balcony>,
    /// Оси со сдвоенными, выступающими и широкими окнами.
    #[serde(default, rename = "double")]
    pub double_axes: Vec<usize>,
    #[serde(default, rename = "bays")]
    pub bay_axes: Vec<usize>,
    #[serde(default, rename = "wide")]
    pub wide_axes: Vec<usize>,
    pub crown: Option<Crown>,
    #[serde(default, rename = "avenueStudy")]
    pub is_avenue: bool,
    #[serde(rename = "lowHeight")]
    pub low_height: Option<f64>,
    pub street: Option<StreetStyle>,
    /// Плитка переполнена: рамы верхних окон видны только вблизи.
    #[serde(default, rename = "compact")]
    pub is_compact: bool,
    #[serde(rename = "fit")]
    pub trim_tiers: Option<Vec<TrimTier>>,
    /// Ряды мест для лепнины: середина, половина ширины, что можно ставить.
    #[serde(default, rename = "fitSlots")]
    pub trim_slots: Vec<Vec<f64>>,
    #[serde(default, rename = "fitH")]
    pub trim_height: f64,
    pub west: Option<WestStyle>,
    #[serde(default, rename = "east")]
    pub is_east: bool,
    pub entry: Option<HashMap<usize, Door>>,
    /// Надстройка: прежняя стена остаётся под фасадом.
    #[serde(rename = "stockRise")]
    pub stock_rise: Option<f64>,
    #[serde(default, rename = "study12")]
    pub is_documented: bool,
    #[serde(default, rename = "inset")]
    pub is_inset: bool,
}

/// Обмеренная тяга: низ, верх, вынос, цвет и подробность.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct Course {
    pub low: f64,
    pub high: f64,
    pub depth: f64,
    pub color: Rgb,
    pub detail: u8,
}

/// Окна этажа: низ и верх в долях этажа.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct WindowRow {
    pub bottom: f64,
    pub top: f64,
    pub width: f64,
    pub depth: f64,
    pub glass: Rgb,
    pub frame: Rgb,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct SideProfile {
    pub courses: Vec<Course>,
    #[serde(rename = "levels")]
    pub windows: Vec<WindowRow>,
}

/// Скос тяги на углу: правый ли край и куда он ведёт.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct CourseEnd {
    pub is_right: f64,
    pub along: f64,
    pub out: f64,
}

/// Боковая стена обмеренного дома.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct SideHouse {
    pub front: [[f64; 2]; 2],
    pub portal: Portal,
    #[serde(rename = "narrow")]
    pub is_narrow: bool,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub doors: Vec<usize>,
    pub gate: Option<f64>,
    pub base: Rgb,
    pub wall: Rgb,
    pub trim: Rgb,
    pub surface: Surface,
    pub profile: SideProfile,
    pub ends: Vec<CourseEnd>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct SideWall {
    pub house: SideHouse,
    pub width: f64,
    /// Номера точек в плоском списке координат: вдвое больше номеров рёбер.
    pub edges: Vec<usize>,
    #[serde(rename = "narrow")]
    pub is_narrow: bool,
    /// Грани подробнее этого рисует улица, остальные плитка.
    #[serde(rename = "roofLod")]
    pub far_detail: u8,
    pub passage: Option<f64>,
}

/// Дом карты и его фасад.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct IslandRow {
    pub house: FacadeHouse,
    pub tile: usize,
    #[serde(rename = "host")]
    pub building: usize,
    pub height: f64,
    pub width: f64,
    #[serde(rename = "minLod")]
    min_detail: Option<u8>,
    #[serde(rename = "roofLod")]
    roof_detail: Option<u8>,
    #[serde(default, rename = "special")]
    pub is_special: bool,
    pub passage: Option<f64>,
    /// Грани с какой по какую подробность рисует улица.
    #[serde(rename = "extra")]
    pub street_details: Option<[u8; 2]>,
    #[serde(default, rename = "returns")]
    pub sides: Vec<SideWall>,
    #[serde(rename = "narrow")]
    pub is_narrow: Option<bool>,
    /// Дом, без которого этот фасад не показывается.
    pub partner: Option<usize>,
    /// Этот фасад рисует сосед.
    #[serde(default, rename = "covered")]
    pub is_covered: bool,
}

impl IslandRow {
    /// Грани проще этой плитка не рисует. `None`: не рисует никакие.
    pub fn far_detail(&self) -> Option<u8> {
        self.roof_detail.or(self.min_detail)
    }
}

/// В файле номер точки в плоском списке координат, он вдвое больше номера ребра.
fn edge_number<'de, D: serde::Deserializer<'de>>(source: D) -> Result<usize, D::Error> {
    usize::deserialize(source).map(|start| start / 2)
}

/// Стена дома, какой её застали при обмере.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct MeasuredWall {
    #[serde(rename = "id")]
    pub building: usize,
    pub tile: usize,
    /// Номер ребра внешнего контура.
    #[serde(deserialize_with = "edge_number")]
    pub edge: usize,
    pub points: Vec<[f64; 2]>,
    pub width: f64,
    pub height: f64,
    pub flags: u8,
    pub passage: Option<f64>,
    pub style: u8,
    /// Низ части дома над землёй, если она висит.
    #[serde(rename = "min")]
    pub base: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum CornerKind {
    Bank,
    Union,
    Bosse,
    Waw,
    Chap,
    Mak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum CornerPart {
    Right,
    Left,
    WestBay,
    Mezzanine,
    South,
    Corner,
    North,
    East,
    Chamfer,
    NewSide,
    Line,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct CornerProfile {
    /// Тяги: низ, верх, вынос.
    pub courses: Vec<[f64; 3]>,
}

/// Обмеренная стена углового дома.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct CornerHouse {
    pub front: [[f64; 2]; 2],
    pub portal: Portal,
    pub wall: Rgb,
    pub base: Rgb,
    pub trim: Rgb,
    pub kind: CornerKind,
    pub part: CornerPart,
    /// Оси окон каждого этажа в долях ширины.
    pub axes: Vec<Vec<f64>>,
    pub entries: Vec<f64>,
    /// Высоты этажей в метрах.
    pub levels: Vec<f64>,
    /// Куда уходят тяги за левый и правый край.
    pub returns: [f64; 2],
    pub profile: CornerProfile,
    /// Передние углы надстройки.
    pub cap: Option<[[f64; 2]; 2]>,
    #[serde(default)]
    pub doors: Vec<usize>,
    #[serde(default)]
    pub balconies: Vec<[usize; 2]>,
    #[serde(default)]
    pub projection: Vec<usize>,
    #[serde(default, rename = "blind")]
    pub blind_axes: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct CornerRow {
    pub house: CornerHouse,
    pub host: MeasuredWall,
    /// Дом пониже, который продолжает стену.
    pub low: Option<MeasuredWall>,
    #[serde(rename = "minLod")]
    pub far_detail: u8,
    /// Какая доля стены обмерена.
    pub fraction: f64,
    pub cap: Option<MeasuredWall>,
}

pub(super) fn read_island() -> Vec<IslandRow> {
    const SOURCE: &str = include_str!("../../../../../client/src/engine/worker/facades/island.json");
    serde_json::from_str(SOURCE).expect("файл проверен сборкой")
}

pub(super) fn read_corners() -> Vec<CornerRow> {
    const SOURCE: &str = include_str!("../../../../../client/src/engine/worker/facades/center.json");
    serde_json::from_str(SOURCE).expect("файл проверен сборкой")
}
