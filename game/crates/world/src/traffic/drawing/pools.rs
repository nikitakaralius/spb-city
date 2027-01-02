//! Копии моделей по дальности: подробные, упрощённые, самые близкие и коробки вдали.

use std::f64::consts::PI;

use shared::js::{max, min};

use crate::traffic::models::{Detail, VehicleKind};

const KINDS: usize = VehicleKind::ALL.len();
const NEAR_CAPACITY: usize = 150;
const FAR_CAPACITY: usize = 1500;
const HERO_CAPACITY: usize = 32;
/// Чисел на копию.
pub const COPY_SIZE: usize = 12;

/// Какую сетку рисует набор копий.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolModel {
    Near(VehicleKind),
    Far(VehicleKind),
    /// Самая подробная модель, до первой нужды вместо неё стоит упрощённая.
    Hero(VehicleKind),
    /// Коробка на колёсах.
    Box,
}

/// Копии одной сетки: место от середины кадра, поворот, размеры, цвет с колёсами, руль, наклоны и огни.
#[derive(Clone, Debug)]
pub struct Pool {
    pub model: PoolModel,
    pub(super) copies: Vec<f32>,
    pub(super) count: usize,
    parked_count: usize,
    /// С какой копии числа сменились в этом кадре.
    pub(super) changed_from: usize,
}

impl Pool {
    fn new(model: PoolModel) -> Self {
        let capacity = match model {
            PoolModel::Near(_) => NEAR_CAPACITY,
            PoolModel::Far(_) | PoolModel::Box => FAR_CAPACITY,
            PoolModel::Hero(_) => HERO_CAPACITY,
        };
        Self { model, copies: vec![0.0; capacity * COPY_SIZE], count: 0, parked_count: 0, changed_from: 0 }
    }

    pub fn capacity(&self) -> usize {
        self.copies.len() / COPY_SIZE
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// Числа копий, по [`COPY_SIZE`] на каждую.
    pub fn copies(&self) -> &[f32] {
        &self.copies[..self.count * COPY_SIZE]
    }

    /// Номер первой копии, которую надо отправить видеокарте.
    pub fn changed_from(&self) -> usize {
        self.changed_from
    }
}

/// Машина, какой её надо нарисовать.
pub(super) struct VehicleCopy {
    pub kind: VehicleKind,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    /// Вширь, вверх и вдоль.
    pub scale: [f64; 3],
    pub paint: f64,
    pub steer: f64,
    pub pitch: f64,
    pub lean: f64,
    pub lights: u32,
    /// Квадрат расстояния до игрока и квадрат расстояния, с которого модель упрощённая.
    pub distance: f64,
    pub detail_distance: f64,
}

/// Квадраты расстояний, на которых меняется подробность.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct ViewDistances {
    pub near: f64,
    pub hero: f64,
    pub boxes: f64,
}

impl ViewDistances {
    pub fn new(quality: usize, is_weak: bool, screen_rows: Option<f64>) -> Self {
        let near = if is_weak { 12.0 } else { [30.0, 55.0, 85.0][quality] };
        let boxes = match screen_rows {
            Some(rows) => {
                let distance = [160.0, 200.0, 260.0][quality] * max(1.0, min(rows / 900.0, 2.0));
                distance * distance
            }
            None if is_weak => 1600.0,
            None if quality < 1 => 14400.0,
            None => f64::INFINITY,
        };
        Self { near: near * near, hero: [0.0, 144.0, 400.0][quality], boxes }
    }
}

/// Размеры коробки, которая вдали заменяет модель; у грузовиков, автобусов, трамваев и судов её нет.
fn box_scale(kind: VehicleKind) -> Option<[f64; 3]> {
    let index = kind.index();
    if !(index < 4 || (8..12).contains(&index) || (28..31).contains(&index) || index == 26) {
        return None;
    }
    let mut bounds = [0.0, 0.0, 1e9, -1e9];
    for &position in &kind.build(Detail::Low).positions {
        let [x, y, z] = position.map(|axis| f64::from(axis as f32));
        bounds = [max(bounds[0], x), max(bounds[1], y), min(bounds[2], z), max(bounds[3], z)];
    }
    Some([min(bounds[0], 1.0) * 0.93, bounds[1] * 0.96, ((bounds[3] - bounds[2]) / 2.0) * 0.95])
}

/// Есть ли у вида самая подробная модель.
fn has_hero(kind: VehicleKind) -> bool {
    kind.index() < VehicleKind::Bus.index() || (26..31).contains(&kind.index())
}

pub(super) struct VehiclePools {
    pub pools: Vec<Pool>,
    box_scales: [Option<[f64; 3]>; KINDS],
    hero_slots: [Option<usize>; KINDS],
    is_hero_loaded: [bool; KINDS],
    wanted_hero: Option<VehicleKind>,
    hero_cooldown: u32,
}

impl VehiclePools {
    pub fn new() -> Self {
        let near = VehicleKind::ALL.map(PoolModel::Near);
        let far = VehicleKind::ALL.map(PoolModel::Far);
        let heroes: Vec<VehicleKind> = VehicleKind::ALL.into_iter().filter(|kind| has_hero(*kind)).collect();
        let models = near.into_iter().chain(far).chain(heroes.iter().copied().map(PoolModel::Hero)).chain([PoolModel::Box]);
        let slot = |kind| heroes.iter().position(|hero| *hero == kind).map(|slot| 2 * KINDS + slot);
        Self {
            pools: models.map(Pool::new).collect(),
            box_scales: VehicleKind::ALL.map(box_scale),
            hero_slots: VehicleKind::ALL.map(slot),
            is_hero_loaded: [false; KINDS],
            wanted_hero: None,
            hero_cooldown: 0,
        }
    }

    /// В какой набор ложится копия, `None`: она слишком далеко.
    fn choose_pool(&mut self, copy: &VehicleCopy, distances: &ViewDistances, is_weak: bool) -> Option<usize> {
        let kind = copy.kind.index();
        let has_box = self.box_scales[kind].is_some();
        if is_weak && copy.distance > 10000.0 && !has_box {
            return None;
        }
        if copy.distance > distances.boxes && has_box {
            return Some(self.pools.len() - 1);
        }
        if copy.distance > copy.detail_distance {
            return Some(KINDS + kind);
        }
        if let Some(slot) = self.hero_slots[kind].filter(|_| copy.distance < distances.hero) {
            if !self.is_hero_loaded[kind] {
                self.wanted_hero = Some(copy.kind);
            } else if self.pools[slot].count < HERO_CAPACITY {
                return Some(slot);
            }
        }
        Some(kind)
    }

    pub fn push(&mut self, copy: &VehicleCopy, origin: [f64; 2], distances: &ViewDistances, is_weak: bool) {
        let Some(index) = self.choose_pool(copy, distances, is_weak) else { return };
        let pool = &mut self.pools[index];
        if pool.count >= pool.capacity() {
            return;
        }
        let mut scale = copy.scale;
        if let (PoolModel::Box, Some(size)) = (pool.model, self.box_scales[copy.kind.index()]) {
            scale = [scale[0] * size[0], scale[1] * size[1], scale[2] * size[2]];
        }
        let numbers = [
            copy.x - origin[0],
            copy.height,
            -(copy.y - origin[1]),
            PI - copy.yaw,
            scale[0],
            scale[1],
            scale[2],
            copy.paint,
            copy.steer,
            copy.pitch,
            copy.lean,
            f64::from(copy.lights),
        ];
        let at = pool.count * COPY_SIZE;
        pool.copies[at..at + COPY_SIZE].copy_from_slice(&numbers.map(|number| number as f32));
        pool.count += 1;
    }

    /// Не больше одной подробной модели за раз: которую пора собрать.
    pub fn take_wanted_hero(&mut self) -> Option<VehicleKind> {
        if self.hero_cooldown > 0 {
            self.hero_cooldown -= 1;
            return None;
        }
        let kind = self.wanted_hero.take()?;
        self.is_hero_loaded[kind.index()] = true;
        self.hero_cooldown = 12;
        Some(kind)
    }

    pub fn clear(&mut self) {
        for pool in &mut self.pools {
            pool.count = 0;
        }
    }

    pub fn keep_parked(&mut self) {
        for pool in &mut self.pools {
            pool.parked_count = pool.count;
            pool.changed_from = 0;
        }
    }

    pub fn restore_parked(&mut self) {
        for pool in &mut self.pools {
            pool.count = pool.parked_count;
            pool.changed_from = pool.parked_count;
        }
    }
}
