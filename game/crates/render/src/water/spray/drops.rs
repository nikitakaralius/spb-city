use super::points::add_points;
use crate::scene::Scene;
use gpu::scene::{Attribute, Buffer, Geometry, NodeKey};
use gpu::shaders::engine::page::water::spray::shaders::{SPRAY_FRAG, SPRAY_VERT};
use shared::js;
use shared::random::Random;

/// Новые капли вытесняют старые.
const DROPS: usize = 3600;

/// Капля: место и скорость, высота отдельно. Больше 0,2 размером это уже клок пены.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub place: [f64; 2],
    pub height: f64,
    pub velocity: [f64; 2],
    pub rise: f64,
    pub size: f64,
}

/// Капли и всплески. Полёт считает шейдер по времени вылета.
#[derive(Debug)]
pub struct Drops {
    pub(super) node: NodeKey,
    pub(super) is_on: bool,
    places: Buffer,
    velocities: Buffer,
    /// вылетевшие в этом кадре
    fresh: Vec<[[f32; 4]; 2]>,
    next: usize,
    last_time: f64,
    now: f64,
}

/// Всплеск.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub place: [f64; 2],
    pub height: f64,
    pub power: f64,
    /// куда сносит, на единицу силы
    pub push: [f64; 2],
}

impl Drops {
    pub(super) fn new(scene: &mut Scene) -> Self {
        let places = Buffer::vertices(vec![-9000f32; DROPS * 4], 4);
        let velocities = Buffer::vertices(vec![0f32; DROPS * 4], 4);
        let geometry = Geometry::new().with("position", Attribute::new(places.clone())).with("aV", Attribute::new(velocities.clone()));
        let node = add_points(scene, geometry, (SPRAY_VERT, SPRAY_FRAG));
        Self { node, is_on: false, places, velocities, fresh: vec![], next: 0, last_time: -9.0, now: 0.0 }
    }

    /// Время волн: им помечают вылетевшие капли.
    pub(super) fn set_time(&mut self, now: f64) {
        self.now = now;
    }

    pub fn add(&mut self, drop: &Drop) {
        let ([x, y], [east, north]) = (drop.place, drop.velocity);
        let place = [x, drop.height, -y, self.now].map(|value| value as f32);
        let velocity = [east, drop.rise, -north, drop.size].map(|value| value as f32);
        self.fresh.push([place, velocity]);
        self.last_time = self.now;
    }

    pub fn burst(&mut self, burst: &Burst, random: &mut dyn Random) {
        let Burst { place: [x, y], height, power, push } = *burst;
        let mut i = 0;
        while f64::from(i) < 20.0 + power * 14.0 {
            let angle = random.unit() * 6.283;
            let speed = random.unit() * 1.5 * power;
            let is_foam = i % 5 == 0;
            let radius = random.unit() * power * 0.9;
            let (sin, cos) = (js::sin(angle), js::cos(angle));
            let rise = if is_foam { 2.8 + random.unit() * 4.2 } else { 3.6 + random.unit() * random.unit() * 7.0 };
            let size = if is_foam { 0.6 + random.unit() * 0.95 } else { 0.04 + random.unit() * 0.09 };
            self.add(&Drop {
                place: [x + cos * radius, y + sin * radius],
                height,
                velocity: [cos * speed + push[0] * power, sin * speed + push[1] * power],
                rise: rise * power.sqrt(),
                size,
            });
            i += 1;
        }
    }

    pub(super) fn are_flying(&self) -> bool {
        self.now - self.last_time < 3.0
    }

    /// Отдаёт новые капли видеокарте.
    pub(super) fn upload(&mut self) {
        let mut left = self.fresh.as_slice();
        while !left.is_empty() {
            let (now, rest) = left.split_at(left.len().min(DROPS - self.next));
            let column = |part: usize| -> Vec<f32> { now.iter().flat_map(|drop| drop[part]).collect() };
            self.places.write(self.next * 4, &column(0));
            self.velocities.write(self.next * 4, &column(1));
            self.next = (self.next + now.len()) % DROPS;
            left = rest;
        }
        self.fresh.clear();
    }
}
