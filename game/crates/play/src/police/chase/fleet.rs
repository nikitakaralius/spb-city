use shared::js::{cos, sin};

use world::traffic::models::VehicleKind;

use crate::net::protocol::PlayerId;
use crate::police::Beat;
use crate::police::world::{CarId, PoliceCar, PoliceWorld};
use crate::road::driver::Driven;

/// Полицейские среди моделей машин: модель и зерно цвета.
/// Полицейские машины среди моделей потока: модель и зерно цвета.
pub const MODELS: [(VehicleKind, f64); 2] = [(VehicleKind::PoliceSedan, 0.9), (VehicleKind::PoliceCrossover, 0.8)];
const SPEED: f64 = 15.0;
/// Номера до него заняты пешими.
const FIRST_NUMBER: u8 = 20;
const NUMBERS: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Ram,
    Block,
}

/// Машина с экипажем.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub car: CarId,
    pub number: u8,
    pub role: Role,
    /// Смещение от оси пути сейчас и к какому стремится.
    pub offset: f64,
    pub lane: f64,
    pub watch: f64,
    pub scan: f64,
    pub has_sight: bool,
    pub stuck: f64,
    /// Секунд ещё сдавать назад.
    pub back: f64,
    /// Пауза после тарана.
    pub rest: f64,
    pub idle: f64,
    /// Другой игрок, за которым едет.
    pub rival: Option<PlayerId>,
    pub search: f64,
    /// Секунд цель скрыта за домом.
    pub faded: f64,
    pub anchor: [f64; 2],
    /// Скорость, отложенная на время паузы.
    held: Option<[f64; 3]>,
}

/// Полицейские машины в мире: ставит их, убирает и замораживает на паузе.
#[derive(Clone, Debug, Default)]
pub struct Fleet {
    pub units: Vec<Unit>,
    enlisted: u32,
}

impl Fleet {
    pub fn forget(&mut self, number: u8) {
        self.units.retain(|unit| unit.number != number);
    }

    pub fn remove(&mut self, world: &mut dyn PoliceWorld, unit: &Unit) {
        self.forget(unit.number);
        world.remove_car(unit.car);
    }

    pub fn remove_all(&mut self, world: &mut dyn PoliceWorld) {
        for unit in std::mem::take(&mut self.units) {
            world.remove_car(unit.car);
        }
    }

    pub fn enlist(&mut self, beat: &mut Beat, [x, y]: [f64; 2], yaw: f64, role: Role) -> bool {
        let level = if beat.player.is_driving() { beat.player.car.height } else { 0.0 };
        let Some(height) = beat.world.ground(x, y, Some(level + 1.5)).filter(|_| !beat.world.is_inside_building(x, y)) else {
            return false;
        };
        let (kind, color_seed) = MODELS[(beat.random.unit() * MODELS.len() as f64) as usize];
        let motion = Driven { x, y, yaw, vx: sin(yaw) * SPEED, vy: cos(yaw) * SPEED, w: 0.0 };
        let car =
            PoliceCar { motion, height: height - 0.15, kind, color_seed, is_lit: true, damage: 0.0, sway: [0.0; 6], is_braked: false };
        let number = FIRST_NUMBER + (self.enlisted % NUMBERS) as u8;
        self.enlisted += 1;
        self.units.push(Unit {
            car: beat.world.add_car(car),
            number,
            role,
            offset: 0.0,
            lane: 0.0,
            watch: beat.random.unit() * 0.3,
            scan: 0.0,
            has_sight: false,
            stuck: 0.0,
            back: 0.0,
            rest: 0.0,
            idle: 0.0,
            rival: None,
            search: 0.0,
            faded: 0.0,
            anchor: [x, y],
            held: None,
        });
        true
    }

    /// Разбитая машина остаётся стоять на улице.
    pub fn abandon(&mut self, world: &mut dyn PoliceWorld, unit: &Unit, car: PoliceCar) {
        self.forget(unit.number);
        world.set_car(unit.car, PoliceCar { is_lit: false, is_braked: true, ..car });
    }

    pub fn freeze(&mut self, world: &mut dyn PoliceWorld) {
        for unit in &mut self.units {
            let Some(mut car) = world.car(unit.car) else { continue };
            let Driven { vx, vy, w, .. } = car.motion;
            unit.held.get_or_insert([vx, vy, w]);
            (car.motion.vx, car.motion.vy, car.motion.w) = (0.0, 0.0, 0.0);
            world.set_car(unit.car, car);
        }
    }

    pub fn unfreeze(&mut self, world: &mut dyn PoliceWorld) {
        for unit in &mut self.units {
            let Some([vx, vy, w]) = unit.held.take() else { continue };
            let Some(mut car) = world.car(unit.car) else { continue };
            (car.motion.vx, car.motion.vy, car.motion.w) = (vx, vy, w);
            world.set_car(unit.car, car);
        }
    }
}
