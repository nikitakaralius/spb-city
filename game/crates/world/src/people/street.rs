use std::sync::Arc;

use shared::city::Road;
use shared::random::Random;

use super::crowd::person::{WalkRoad, YardPath};

/// Машина на улице, какой её видит пешеход.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreetCar {
    /// Свой номер, пока машина на улице.
    pub number: u64,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub speed: f64,
    pub half_length: f64,
    pub half_width: f64,
    pub is_in_convoy: bool,
}

/// Что пешеходам нужно знать о городе вокруг.
pub trait StreetWorld {
    /// Дороги города по номерам.
    fn streets(&self) -> &[Road];
    fn is_inside_building(&self, x: f64, y: f64) -> bool;
    fn is_water(&self, x: f64, y: f64) -> bool;
    /// Высота настила над точкой, не выше `level`.
    fn deck_height(&self, x: f64, y: f64, level: f64) -> Option<f64>;
    /// Попадает ли точка моста `street` на соседнюю дорогу той же высоты.
    fn is_on_another_road(&self, street: usize, place: [f64; 2], height: f64, direction: [f64; 2]) -> bool;
    fn is_on_tram_rails(&self, x: f64, y: f64) -> bool;
    /// Направление дороги, на проезжей части которой лежит точка.
    fn road_direction(&self, x: f64, y: f64) -> Option<[f64; 2]>;
    /// Мост разведён.
    fn is_road_shut(&self, road: &Road) -> bool;
    /// Дороги, у которых в этом узле есть точка: номер дороги и номер точки.
    fn roads_at_node(&self, x: f64, y: f64) -> &[(usize, usize)];
    fn cars(&self) -> &[StreetCar];
    /// Сдвиг светофора на переходе перед человеком.
    fn crossing_phase(&self, x: f64, y: f64, direction: [f64; 2]) -> Option<f64>;
}

/// Место, где может появиться пешеход.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnSpot {
    pub road: WalkRoad,
    pub segment: usize,
    pub along: f64,
    pub place: [f64; 2],
}

/// Таблица мест появления: чем люднее улица, тем чаще её выбирают.
pub trait SpawnPlaces {
    /// Обновляет таблицу вокруг игрока. Отдаёт, готова ли она.
    fn update(&mut self, dt: f64, yards: &[Arc<YardPath>], player: [f64; 2]) -> bool;
    /// Сколько пешеходов набирается вокруг.
    fn total(&self) -> f64;
    fn pick(&mut self, random: &mut dyn Random) -> Option<SpawnSpot>;
    /// Игрок перенёсся: до конца кадра таблица ещё годится, следующее обновление строит её заново.
    fn reset(&mut self);
}
