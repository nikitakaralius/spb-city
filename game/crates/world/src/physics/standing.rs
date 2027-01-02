//! Машины, которые стоят на улице: оставленные игроками, общие в бою, разбитые.

use indexmap::IndexMap;

/// Номер стоящей машины.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CarId(pub u64);

/// Место припаркованной машины: плитка и номер в её списке.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParkedSpot {
    pub tile: usize,
    pub index: usize,
}

/// Во сколько раз кузов больше обычного. Пусто: размер самой модели.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyScale {
    pub height: Option<f64>,
    pub length: Option<f64>,
    pub width: Option<f64>,
}

/// Тело машины, которую сдвинул удар.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StruckBody {
    /// Качка кузова: клевок, крен и прыжок, у каждого рядом скорость.
    pub sway: [f64; 6],
    /// Самый сильный удар.
    pub damage: f64,
    /// Сколько дыма накопилось.
    pub smoke: f64,
    pub is_awake: bool,
    /// Насколько держат тормоза: у брошенной на стоянке единица.
    pub grip: f64,
    pub has_driver: bool,
    /// Откуда машину вытолкнули.
    pub home: Option<ParkedSpot>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandingCar {
    pub x: f64,
    pub y: f64,
    /// Высота осей над землёй вычтена: дорога на 0.15 выше.
    pub z: f64,
    pub yaw: f64,
    /// Скорость по осям города и вращение.
    pub vx: f64,
    pub vy: f64,
    pub spin: f64,
    /// Во сколько раз тяжелее машины игрока.
    pub mass: f64,
    /// Модель, пусто: подбирается по зерну цвета.
    pub kind: Option<u32>,
    pub color_seed: f64,
    /// 0: фары погашены, 1: горят, 7: горят и аварийка.
    pub lit: f64,
    /// Рисуется и мешает проехать.
    pub is_shown: bool,
    /// Общая машина боя: авария её не уносит.
    pub is_anchored: bool,
    /// Ведёт другая игра: здесь её удар только показывают.
    pub is_foreign: bool,
    /// Вместо кузова из потока рисуется своя модель.
    pub is_body_hidden: bool,
    pub scale: BodyScale,
    pub body: Option<StruckBody>,
}

impl Default for StandingCar {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            vx: 0.0,
            vy: 0.0,
            spin: 0.0,
            mass: Self::MASS,
            kind: None,
            color_seed: 0.0,
            lit: 0.0,
            is_shown: true,
            is_anchored: false,
            is_foreign: false,
            is_body_hidden: false,
            scale: BodyScale::default(),
            body: None,
        }
    }
}

impl StandingCar {
    pub const MASS: f64 = 0.8;
}

/// Все стоящие машины по порядку появления.
#[derive(Clone, Debug, Default)]
pub struct StandingCars {
    cars: IndexMap<CarId, StandingCar>,
    last: u64,
}

impl StandingCars {
    pub fn add(&mut self, car: StandingCar) -> CarId {
        self.last += 1;
        self.cars.insert(CarId(self.last), car);
        CarId(self.last)
    }

    pub fn remove(&mut self, id: CarId) -> Option<StandingCar> {
        self.cars.shift_remove(&id)
    }

    pub fn get(&self, id: CarId) -> Option<&StandingCar> {
        self.cars.get(&id)
    }

    pub fn get_mut(&mut self, id: CarId) -> Option<&mut StandingCar> {
        self.cars.get_mut(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (CarId, &StandingCar)> {
        self.cars.iter().map(|(&id, car)| (id, car))
    }

    pub fn len(&self) -> usize {
        self.cars.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cars.is_empty()
    }
}
