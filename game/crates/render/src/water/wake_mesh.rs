use super::ship_wakes::{SplashRing, WakeTrail};
use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, Store};
use shared::js;
use shared::math::length2;

/// Столько последних точек пути помнит след одного судна.
pub(super) const WAKE_POINTS: usize = 44;
pub(super) const MAX_TRAILS: usize = 14;
pub(super) const MAX_RINGS: usize = 48;

const MAX_VERTICES: usize = MAX_TRAILS * WAKE_POINTS * 2 + MAX_RINGS * 4;
const MAX_INDICES: usize = MAX_TRAILS * (WAKE_POINTS - 1) * 6 + MAX_RINGS * 6;

const RING_RADIUS: f64 = 9.0;

/// Вершина: место, форма следа и судно, которое его оставило.
struct Corner {
    place: [f64; 2],
    /// сторона, расстояние от носа, ширина, сила
    shape: [f64; 4],
    /// полуширина и длина судна, скорость, возраст
    ship: [f64; 4],
}

/// Сетка следов: полосы за судами и круги от всплесков.
#[derive(Debug)]
pub(super) struct WakeMesh {
    place_buffer: Buffer,
    shape_buffer: Buffer,
    ship_buffer: Buffer,
    index_buffer: Buffer,
    places: Vec<f32>,
    shapes: Vec<f32>,
    ships: Vec<f32>,
    indices: Vec<u16>,
}

impl WakeMesh {
    pub fn new() -> Self {
        let numbers = |size: usize| Buffer::vertices(vec![0f32; MAX_VERTICES * size], size);
        Self {
            place_buffer: numbers(3),
            shape_buffer: numbers(4),
            ship_buffer: numbers(4),
            index_buffer: Buffer::index(vec![0u16; MAX_INDICES]),
            places: vec![],
            shapes: vec![],
            ships: vec![],
            indices: vec![],
        }
    }

    pub fn geometry(&self) -> Geometry {
        let mut geometry = Geometry::new()
            .with("position", Attribute::new(self.place_buffer.clone()))
            .with("aD", Attribute::new(self.shape_buffer.clone()))
            .with("aE", Attribute::new(self.ship_buffer.clone()));
        geometry.set_index(Some(self.index_buffer.clone()));
        geometry
    }

    pub fn clear(&mut self) {
        self.places.clear();
        self.shapes.clear();
        self.ships.clear();
        self.indices.clear();
    }

    fn count(&self) -> u16 {
        (self.places.len() / 3) as u16
    }

    fn add_corner(&mut self, Corner { place: [x, y], shape, ship }: Corner) {
        self.places.extend([x as f32, y as f32, 0.0]);
        self.shapes.extend(shape.map(|value| value as f32));
        self.ships.extend(ship.map(|value| value as f32));
    }

    pub fn add_trail(&mut self, trail: &WakeTrail, now: f64) {
        let (speed, count) = (trail.speed, trail.points.len());
        if speed < 0.35 || count < 3 {
            return;
        }
        let (sin, cos) = (js::sin(trail.heading), js::cos(trail.heading));
        let bow = [trail.bow[0] + sin * 1.2, trail.bow[1] + cos * 1.2];
        let mut normal = [cos, -sin];
        let (mut previous, mut distance) = (bow, 0.0);
        let first = self.count();
        let strength = js::min(1.6, 0.35 + speed * 0.16) * if trail.ship_length > 30.0 { 1.3 } else { 1.0 };
        let points = trail.points.iter().enumerate().map(|(i, point)| (Some(i), point.place.map(f64::from), f64::from(point.time)));
        for (index, [x, y], time) in std::iter::once((None, bow, now)).chain(points) {
            let (dx, dy) = (previous[0] - x, previous[1] - y);
            let length = length2(dx, dy);
            if index.is_some() && length < 0.05 {
                continue;
            }
            distance += length;
            if length > 0.05 {
                normal = [normal[0] * 0.5 + dy / length * 0.5, normal[1] * 0.5 - dx / length * 0.5];
                let size = js::or(length2(normal[0], normal[1]), 1.0);
                normal = normal.map(|part| part / size);
            }
            let spread = trail.half_width + 3.0 + distance * 0.42;
            let passed = index.unwrap_or(0) as f64 / (count - 1) as f64;
            let fade = strength * js::pow(1.0 - passed, 0.6);
            let age = if index.is_none() { 0.0 } else { js::max(0.0, now - time) };
            for side in [1.0, -1.0] {
                self.add_corner(Corner {
                    place: [x + normal[0] * spread * side, y + normal[1] * spread * side],
                    shape: [side, distance - 1.2, spread, fade],
                    ship: [trail.half_width, trail.ship_length, speed, age],
                });
            }
            if self.count() - first > 2 {
                let start = self.count() - 4;
                self.indices.extend([0, 1, 2, 1, 3, 2].map(|corner| start + corner));
            }
            previous = [x, y];
        }
    }

    pub fn add_ring(&mut self, ring: &SplashRing, now: f64) {
        let first = self.count();
        let [x, y] = ring.place;
        for [right, up] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            self.add_corner(Corner {
                place: [x + right * RING_RADIUS, y + up * RING_RADIUS],
                shape: [right, up, RING_RADIUS, ring.strength],
                ship: [-1.0, 0.0, 0.0, now - ring.start],
            });
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// Отдаёт собранное видеокарте. false: рисовать нечего.
    pub fn upload(&self, store: &mut Store, geometry: GeometryKey) -> bool {
        if self.indices.is_empty() {
            return false;
        }
        self.place_buffer.write(0, &self.places);
        self.shape_buffer.write(0, &self.shapes);
        self.ship_buffer.write(0, &self.ships);
        self.index_buffer.write(0, &self.indices);
        store[geometry].set_draw_range(0, self.indices.len());
        true
    }
}
