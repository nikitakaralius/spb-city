//! Город из прямоугольных стен. Стены мешают ходить, видеть и стрелять.

use std::cell::Cell;

use indexmap::IndexMap;
use play::net::peers::Rival;
use play::police::Beat;
use play::police::patrol::{Cop, PoliceShot, SLOTS};
use play::police::suspect::{Fugitive, FugitiveCar};
use play::police::world::{CarId, PoliceCar, PoliceWorld, StreetCar};
use play::road::graph::Street;
use play::shots::Terrain;
use shared::js::{cos, sin};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::random::{Random, SeededRandom};

#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub left: f64,
    pub right: f64,
    pub low: f64,
    pub high: f64,
}

pub const fn wall(left: f64, right: f64, low: f64, high: f64) -> Wall {
    Wall { left, right, low, high }
}

#[derive(Clone, Debug)]
pub struct Road {
    pub points: Vec<f32>,
    pub width: f64,
    pub class: u8,
}

pub fn road(points: &[[f32; 2]]) -> Road {
    Road { points: points.as_flattened().to_vec(), width: 10.0, class: 1 }
}

/// Сетка улиц с перекрёстками через 80 метров от -400 до 400.
pub fn grid() -> Vec<Road> {
    let marks: Vec<f32> = (0..=10).map(|i| i as f32 * 80.0 - 400.0).collect();
    let along = |fixed: f32, is_row: bool| {
        let points: Vec<[f32; 2]> = marks.iter().map(|&mark| if is_row { [mark, fixed] } else { [fixed, mark] }).collect();
        road(&points)
    };
    marks.iter().flat_map(|&fixed| [along(fixed, true), along(fixed, false)]).collect()
}

/// Как полиция видит в этом городе.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eyes {
    /// По-настоящему, стены мешают.
    Real,
    /// Как скажут. Игрок полицию на экране не видит.
    Given { player_seen: bool, rivals_seen: bool },
}

pub struct Town {
    pub walls: Vec<Wall>,
    /// Через любое место ничего не видно.
    pub is_blind: bool,
    pub solid: Box<dyn Fn(f64, f64) -> bool>,
    pub floor: Box<dyn Fn(f64, f64, f64) -> Option<f64>>,
    /// На сколько метров вправо стоящая машина сдвигает прохожего.
    pub shove: f64,
    pub asked: Cell<u32>,
    pub roads: Vec<Road>,
    pub cars: IndexMap<CarId, PoliceCar>,
    pub traffic: Vec<StreetCar>,
    pub trams: Vec<Vec<[f64; 3]>>,
    pub last_car: u64,
    pub eyes: Eyes,
    pub clock: Cell<f64>,
    pub clock_step: f64,
    /// Упавшие фигуры и убрали ли их.
    pub fallen: IndexMap<usize, bool>,
    /// Где фигуры стояли в конце прошлого кадра.
    pub shown: [Vec3; SLOTS],
    pub are_figures_ready: bool,
    pub shots: Vec<(PoliceShot, f64)>,
    pub impacts: usize,
    pub wounds: Vec<(f64, [f64; 2])>,
    pub is_protected: bool,
    pub dead: f64,
}

impl Default for Town {
    fn default() -> Self {
        Self {
            walls: Vec::new(),
            is_blind: false,
            solid: Box::new(|_, _| false),
            floor: Box::new(|_, _, _| Some(0.0)),
            shove: 0.0,
            asked: Cell::new(0),
            roads: Vec::new(),
            cars: IndexMap::new(),
            traffic: Vec::new(),
            trams: Vec::new(),
            last_car: 0,
            eyes: Eyes::Real,
            clock: Cell::new(0.0),
            clock_step: 0.0,
            fallen: IndexMap::new(),
            shown: [Vec3::ZERO; SLOTS],
            are_figures_ready: true,
            shots: Vec::new(),
            impacts: 0,
            wounds: Vec::new(),
            is_protected: false,
            dead: 0.0,
        }
    }
}

impl Town {
    pub fn with_walls(walls: &[Wall]) -> Self {
        Self { walls: walls.to_vec(), ..Self::default() }
    }

    pub fn is_blocked(&self, x: f64, y: f64) -> bool {
        self.walls.iter().any(|wall| x > wall.left && x < wall.right && y > wall.low && y < wall.high)
    }

    /// Место преграды на луче.
    fn trace(&self, from: Vec3, dir: Vec3, range: f64) -> Result<Vec3, Vec3> {
        if self.is_blind {
            return Err(from);
        }
        let at = |distance: f64| Vec3::new(from.x + dir.x * distance, from.y + dir.y * distance, from.z + dir.z * distance);
        let mut distance = 0.0;
        while distance < range {
            let point = at(distance);
            if point.y < 0.0 || self.is_blocked(point.x, -point.z) {
                return Err(point);
            }
            distance += 0.1;
        }
        Ok(at(range))
    }
}

impl Terrain for Town {
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64> {
        (self.floor)(x, y, below.unwrap_or(f64::INFINITY))
    }

    fn has_water(&self, _: f64, _: f64) -> bool {
        false
    }

    fn water_level(&self) -> f64 {
        -1.5
    }
}

impl PoliceWorld for Town {
    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.is_blocked(x, y)
    }

    fn is_solid(&self, x: f64, y: f64) -> bool {
        self.asked.set(self.asked.get() + 1);
        (self.solid)(x, y)
    }

    fn walk_past_cars(&self, _: [f64; 2], [x, y]: [f64; 2]) -> [f64; 2] {
        [x + self.shove, y]
    }

    fn is_clear(&self, from: Vec3, dir: Vec3, reach: f64) -> bool {
        self.trace(from, dir, reach).is_ok()
    }

    fn streets_version(&self) -> u64 {
        1
    }

    fn streets(&self) -> Vec<Street<'_>> {
        self.roads.iter().map(|road| Street { points: &road.points, width: road.width, class: road.class }).collect()
    }

    fn street_cars(&self) -> Vec<StreetCar> {
        let police = self.cars.iter().map(|(&id, car)| StreetCar { id: Some(id), x: car.motion.x, y: car.motion.y, is_bus: false });
        self.traffic.iter().copied().chain(police).collect()
    }

    fn trams(&self) -> Vec<Vec<[f64; 3]>> {
        self.trams.clone()
    }

    fn milliseconds(&self) -> f64 {
        self.clock.set(self.clock.get() + self.clock_step);
        self.clock.get()
    }

    fn add_car(&mut self, car: PoliceCar) -> CarId {
        self.last_car += 1;
        self.cars.insert(CarId(self.last_car), car);
        CarId(self.last_car)
    }

    fn car(&self, id: CarId) -> Option<PoliceCar> {
        self.cars.get(&id).copied()
    }

    fn set_car(&mut self, id: CarId, car: PoliceCar) {
        self.cars.insert(id, car);
    }

    fn remove_car(&mut self, id: CarId) {
        self.cars.shift_remove(&id);
    }

    fn are_figures_ready(&self) -> bool {
        self.are_figures_ready
    }

    fn muzzle(&self, cop: &Cop) -> Vec3 {
        let foot = self.shown[cop.slot];
        Vec3::new(foot.x + 0.3 + sin(cop.yaw) * 0.24, foot.y + 1.4 + 0.05, foot.z - cos(cop.yaw) * 0.24)
    }

    fn is_down(&self, slot: usize) -> bool {
        self.fallen.contains_key(&slot)
    }

    fn is_buried(&self, slot: usize) -> bool {
        self.fallen.get(&slot).copied().unwrap_or(true)
    }

    fn revive(&mut self, slot: usize) {
        self.fallen.shift_remove(&slot);
    }

    fn fell(&mut self, slot: usize, _: Vec3) {
        self.fallen.insert(slot, false);
    }

    fn strike_town(&mut self, from: Vec3, dir: Vec3, reach: f64, _: &mut dyn Random) -> Vec3 {
        self.impacts += 1;
        self.trace(from, dir, reach).unwrap_or_else(|point| point)
    }

    fn show_shot(&mut self, shot: &PoliceShot, _: &Cop, distance: f64, _: &mut dyn Random) {
        self.shots.push((*shot, distance));
    }

    fn hurt_player(&mut self, wound: f64, _: &'static str, from: [f64; 2]) {
        if !self.is_protected {
            self.wounds.push((wound, from));
        }
    }

    fn player_dead(&self) -> f64 {
        self.dead
    }

    fn sees(&self, from: [f64; 2], height: f64, target: [f64; 2], eyes: f64, reach: f64) -> bool {
        if let Eyes::Given { rivals_seen, .. } = self.eyes {
            return rivals_seen;
        }
        let way = Vec3::new(target[0] - from[0], eyes - 0.1 - height, -(target[1] - from[1]));
        let length = shared::js::hypot(&way.to_array());
        length <= reach && (length < 1.5 || self.is_clear(Vec3::new(from[0], height, -from[1]), way.map(|one| one / length), length - 0.6))
    }

    fn sees_player(&self, player: &Fugitive, from: [f64; 2], height: f64, reach: f64) -> bool {
        match self.eyes {
            Eyes::Given { player_seen, .. } => player_seen,
            Eyes::Real => self.sees(from, height, [player.x, player.y], player.eyes, reach),
        }
    }

    fn is_on_screen(&self, player: &Fugitive, [x, y]: [f64; 2], height: f64) -> bool {
        let (dx, dy) = (x - player.x, y - player.y);
        let length = shared::js::hypot(&[dx, dy]);
        let is_ahead = (dx * sin(player.yaw) + dy * cos(player.yaw)) / length > 0.45;
        let is_seen = || length < 14.0 || (is_ahead && self.sees_player(player, [x, y], height + 1.62, 220.0));
        self.eyes == Eyes::Real && is_seen()
    }
}

/// Игрок стоит в начале координат и смотрит на север.
pub fn pedestrian() -> Fugitive {
    Fugitive { mode: PlayerMode::Walk, x: 0.0, y: 0.0, ground: 0.0, eyes: 1.72, yaw: 0.0, car: FugitiveCar::default() }
}

/// Город, игрок и всё, что нужно полиции на один шаг.
pub struct Stand {
    pub town: Town,
    pub player: Fugitive,
    pub rivals: Vec<Rival>,
    pub random: SeededRandom,
    pub shots: Vec<PoliceShot>,
}

impl Stand {
    pub fn new(town: Town) -> Self {
        Self { town, player: pedestrian(), rivals: Vec::new(), random: SeededRandom::new(1), shots: Vec::new() }
    }

    pub fn beat(&mut self) -> Beat<'_> {
        let Self { town, player, rivals, random, shots } = self;
        Beat { world: town, player, rivals, random, shots }
    }
}
