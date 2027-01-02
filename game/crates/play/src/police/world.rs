use shared::js::{cos, hypot, sin};
use shared::math::Vec3;
use shared::random::Random;

use super::patrol::{Cop, PoliceShot};
use super::suspect::Fugitive;
use crate::road::driver::Driven;
use crate::road::graph::Street;
use crate::shots::Terrain;

/// Дальше полицейский никого не видит.
pub const VIEW: f64 = 60.0;
/// Высота глаз полицейского.
pub const EYES: f64 = 1.62;
const TOUCHING: f64 = 1.5;
const AROUND: f64 = 14.0;
const HORIZON: f64 = 220.0;

/// Номер полицейской машины у того, кто её двигает.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CarId(pub u64);

/// Тело полицейской машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoliceCar {
    pub motion: Driven,
    pub height: f64,
    /// Модель машины и зерно её цвета.
    pub kind: u32,
    pub color_seed: f64,
    /// Мигалки и фары горят.
    pub is_lit: bool,
    pub damage: f64,
    /// Качка кузова: три пары «место, скорость».
    pub sway: [f64; 6],
    /// Держится на тормозах: стоит на улице разбитая.
    pub is_braked: bool,
}

impl PoliceCar {
    pub const MASS: f64 = 1.15;
    /// Во сколько раз больше обычной машины.
    pub const SIZE: f64 = 1.03;

    pub fn place(&self) -> [f64; 2] {
        [self.motion.x, self.motion.y]
    }
}

/// Машина на улице: из потока, стоящая или полицейская.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreetCar {
    /// Есть только у полицейской.
    pub id: Option<CarId>,
    pub x: f64,
    pub y: f64,
    pub is_bus: bool,
}

/// Город вокруг полиции. Места в осях города, точки `Vec3` в осях сцены.
pub trait PoliceWorld: Terrain {
    fn is_inside_building(&self, x: f64, y: f64) -> bool;

    /// Столб, дерево или ограда.
    fn is_solid(&self, x: f64, y: f64) -> bool;

    /// Куда человек придёт, если по пути его не пустят стоящие машины.
    fn walk_past_cars(&self, from: [f64; 2], to: [f64; 2]) -> [f64; 2];

    /// Нет ли на луче домов и земли. Люди не мешают.
    fn is_clear(&self, from: Vec3, dir: Vec3, reach: f64) -> bool;

    /// Меняется, когда меняется список улиц.
    fn streets_version(&self) -> u64;

    /// Улицы, по которым сейчас можно ехать.
    fn streets(&self) -> Vec<Street<'_>>;

    /// Поток, потом стоящие, среди них и полицейские.
    fn street_cars(&self) -> Vec<StreetCar>;

    /// Вагоны каждого трамвая: место и курс.
    fn trams(&self) -> Vec<Vec<[f64; 3]>>;

    /// Миллисекунды своих часов: карту путей считают понемногу, чтобы не задержать кадр.
    fn milliseconds(&self) -> f64;

    fn add_car(&mut self, car: PoliceCar) -> CarId;

    /// Пусто, если машину уже убрали.
    fn car(&self, id: CarId) -> Option<PoliceCar>;

    fn set_car(&mut self, id: CarId, car: PoliceCar);

    fn remove_car(&mut self, id: CarId);

    /// Фигуры полицейских уже стоят в городе. Пока нет, полиция не приходит.
    fn are_figures_ready(&self) -> bool {
        true
    }

    /// Дуло в руке полицейского.
    fn muzzle(&self, cop: &Cop) -> Vec3;

    /// Фигуру уронили.
    fn is_down(&self, slot: usize) -> bool;

    /// Упавшего уже убрали с улицы.
    fn is_buried(&self, slot: usize) -> bool;

    /// Фигура снова стоит, её можно показать в другом месте.
    fn revive(&mut self, slot: usize);

    fn fell(&mut self, slot: usize, dir: Vec3);

    /// Пуля попадает в город. Ответ: где.
    fn strike_town(&mut self, from: Vec3, dir: Vec3, reach: f64, random: &mut dyn Random) -> Vec3;

    /// Вспышка, след пули и звук. `distance`: метров до игрока.
    fn show_shot(&mut self, shot: &PoliceShot, shooter: &Cop, distance: f64, random: &mut dyn Random);

    /// Ранит своего игрока и, если рана засчитана, показывает стрелку на `from`.
    fn hurt_player(&mut self, wound: f64, cause: &'static str, from: [f64; 2]);

    /// Сколько секунд игрок мёртв, ноль: жив.
    fn player_dead(&self) -> f64;

    /// Нет ли домов между глазами на высоте `height` и глазами цели.
    fn sees(&self, from: [f64; 2], height: f64, target: [f64; 2], eyes: f64, reach: f64) -> bool {
        let way = Vec3::new(target[0] - from[0], eyes - 0.1 - height, -(target[1] - from[1]));
        let length = hypot(&[way.x, way.y, way.z]);
        if length > reach {
            return false;
        }
        let dir = Vec3::new(way.x / length, way.y / length, way.z / length);
        length < TOUCHING || self.is_clear(Vec3::new(from[0], height, -from[1]), dir, length - 0.6)
    }

    fn sees_player(&self, player: &Fugitive, from: [f64; 2], height: f64, reach: f64) -> bool {
        self.sees(from, height, [player.x, player.y], player.eyes, reach)
    }

    /// Видит ли игрок человека или машину в этой точке.
    fn is_on_screen(&self, player: &Fugitive, [x, y]: [f64; 2], height: f64) -> bool {
        let (dx, dy) = (x - player.x, y - player.y);
        let length = hypot(&[dx, dy]);
        let is_ahead = || (dx * sin(player.yaw) + dy * cos(player.yaw)) / length > 0.45;
        length < AROUND || (is_ahead() && self.sees_player(player, [x, y], height + EYES, HORIZON))
    }
}
