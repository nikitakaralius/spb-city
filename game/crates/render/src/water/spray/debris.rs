use super::Moment;
use crate::instances::DynamicInstances;
use crate::scene::Scene;
use shared::geometry::PropMesh;
use shared::js;
use shared::math::{Vec3, length2};
use shared::random::Random;

const DARK_WOOD: [f64; 4] = [0.3, 0.2, 0.11, 0.0];
const LIGHT_WOOD: [f64; 4] = [0.46, 0.34, 0.2, 0.0];
const DARK_METAL: [f64; 4] = [0.1, 0.11, 0.12, 0.0];
const BENCH_GREEN: [f64; 4] = [0.16, 0.26, 0.2, 0.0];
const CASE_RED: [f64; 4] = [0.42, 0.08, 0.06, 0.0];

const KINDS: usize = 5;
const PIECES: usize = 42;
/// Столько вещей одного вида помещается в сетку.
const CAPACITY: usize = 10;

/// Вещь, которую несёт вода.
#[derive(Clone, Copy, Debug)]
struct Piece {
    kind: usize,
    place: [f64; 2],
    angle: f64,
    spin: f64,
    velocity: [f64; 2],
    is_afloat: bool,
    /// уже плавала: в следующий раз появится где угодно вокруг, а не впереди
    has_spawned: bool,
}

/// Мусор, который несёт по улицам в наводнение.
#[derive(Debug)]
pub(super) struct Debris {
    meshes: [DynamicInstances; KINDS],
    pieces: Vec<Piece>,
    is_shown: bool,
}

fn crate_shape() -> PropMesh {
    let mut shape = PropMesh::default();
    shape.block([0.0, -0.35, 0.0], [0.9, 0.7, 0.9], LIGHT_WOOD);
    for side in [-0.38, 0.38] {
        shape.block([side, -0.37, 0.0], [0.1, 0.74, 0.96], DARK_WOOD);
        shape.block([0.0, -0.37, side], [0.96, 0.74, 0.1], DARK_WOOD);
    }
    shape.block([0.0, 0.36, 0.0], [0.96, 0.05, 0.96], DARK_WOOD);
    shape
}

fn barrel_shape() -> PropMesh {
    let mut shape = PropMesh::default();
    let staves = [[0.24, 0.0], [0.31, 0.3], [0.31, 0.55], [0.24, 0.85], [0.01, 0.86]];
    shape.cylinder([0.0, -0.35, 0.0], &staves, DARK_WOOD, 10, [1.0; 2]);
    for hoop in [0.05, 0.3, 0.55] {
        shape.cylinder([0.0, hoop - 0.3, 0.0], &[[0.315, 0.0], [0.315, 0.07]], DARK_METAL, 10, [1.0; 2]);
    }
    shape
}

fn pallet_shape() -> PropMesh {
    let mut shape = PropMesh::default();
    for i in 0..4 {
        let across = f64::from(i);
        shape.block([(across - 1.5) * 0.24, -0.02, f64::from(i % 2) * 0.2], [0.2, 0.06, 2.6], LIGHT_WOOD);
    }
    for z in [-0.9, 0.9] {
        shape.block([0.0, 0.04, z], [1.0, 0.06, 0.14], DARK_WOOD);
    }
    shape
}

fn bench_shape() -> PropMesh {
    let mut shape = PropMesh::default();
    shape.block([0.0, 0.05, 0.0], [1.7, 0.07, 0.42], BENCH_GREEN);
    shape.block([0.0, 0.38, -0.22], [1.7, 0.36, 0.06], BENCH_GREEN);
    for side in [-0.7, 0.7] {
        shape.block([side, -0.3, 0.0], [0.07, 0.36, 0.4], DARK_METAL);
        shape.block([side, 0.1, -0.22], [0.07, 0.6, 0.07], DARK_METAL);
    }
    shape
}

fn suitcase_shape() -> PropMesh {
    let mut shape = PropMesh::default();
    shape.block([0.0, -0.2, 0.0], [0.75, 0.5, 0.5], CASE_RED);
    shape.block([0.0, 0.3, 0.0], [0.3, 0.05, 0.06], DARK_METAL);
    shape.block([-0.2, -0.21, 0.0], [0.07, 0.52, 0.52], DARK_WOOD);
    shape.block([0.2, -0.21, 0.0], [0.07, 0.52, 0.52], DARK_WOOD);
    shape
}

impl Piece {
    fn new(kind: usize, random: &mut dyn Random) -> Self {
        let (angle, spin) = (random.unit() * 6.3, (random.unit() - 0.5) * 0.5);
        Self { kind, angle, spin, place: [1e9, 0.0], velocity: [0.0; 2], is_afloat: false, has_spawned: false }
    }

    fn respawn(&mut self, &Moment { viewer, city, .. }: &Moment, random: &mut dyn Random) {
        let (spread, reach) = if self.has_spawned { (5.0, 95.0) } else { (2.2, 60.0) };
        for _ in 0..5 {
            let angle = viewer.yaw + (random.unit() - 0.5) * spread;
            let distance = 8.0 + random.unit() * reach;
            let [x, y] = [viewer.x + js::sin(angle) * distance, viewer.y + js::cos(angle) * distance];
            self.place = [x, y];
            if city.is_navigable(x, y) {
                (self.is_afloat, self.has_spawned) = (true, true);
                self.velocity = [1.0 + random.unit() * 0.5, 0.2];
                return;
            }
        }
        self.is_afloat = false;
    }

    /// Ведёт по течению и обходит стены.
    fn steer(&mut self, now: &Moment, random: &mut dyn Random) {
        let Moment { viewer, city, .. } = now;
        let ([x, y], [east, north]) = (self.place, self.velocity);
        let distance = length2(x - viewer.x, y - viewer.y);
        if !self.is_afloat || distance > 120.0 {
            self.respawn(now, random);
        } else if city.is_navigable(x + east * 1.6, y + north * 1.6) {
            self.velocity = [east + (1.35 - east) * 0.3, north + (0.25 - north) * 0.3];
        } else {
            let sideways = if city.is_navigable(x, y + 2.0) {
                1.0
            } else if city.is_navigable(x, y - 2.0) {
                -1.0
            } else {
                0.0
            };
            if sideways == 0.0 && !city.is_navigable(x, y) {
                self.is_afloat = false;
            }
            self.velocity = [if sideways == 0.0 { -0.4 } else { 0.15 }, sideways * 1.1];
            self.spin = (random.unit() - 0.5) * 1.6;
        }
    }
}

impl Debris {
    pub fn new(scene: &mut Scene) -> Self {
        let shapes = [crate_shape(), barrel_shape(), pallet_shape(), bench_shape(), suitcase_shape()];
        let meshes = shapes.map(|shape| DynamicInstances::of_prop(scene, &shape, CAPACITY));
        for instances in &meshes {
            scene.meshes[instances.mesh].is_on = false;
        }
        Self { meshes, pieces: Vec::new(), is_shown: false }
    }

    fn draw(&mut self, scene: &mut Scene, &Moment { level, sea, viewer, .. }: &Moment) {
        for (kind, instances) in self.meshes.iter().enumerate() {
            let (mut places, mut params) = (Vec::new(), Vec::new());
            for piece in self.pieces.iter().filter(|piece| piece.kind == kind && piece.is_afloat) {
                let [x, y] = piece.place;
                let wave = sea.height(x, y);
                let place = [x - viewer.x, level + wave - 0.04, -(y - viewer.y), piece.angle + wave * 0.6];
                places.extend(place.map(|value| value as f32));
                params.extend([1f32, 1.0, 1.0, 0.3]);
            }
            instances.places.write(0, &places);
            instances.params.write(0, &params);
            instances.origin.set(Vec3::new(viewer.x, 0.0, -viewer.y));
            instances.set_count(scene, places.len() / 4);
            scene.meshes[instances.mesh].is_on = !places.is_empty();
        }
        self.is_shown = true;
    }

    /// frame: номер кадра наводнения.
    pub fn step(&mut self, scene: &mut Scene, now: &Moment, frame: usize, random: &mut dyn Random) {
        if self.pieces.is_empty() {
            self.pieces = (0..PIECES).map(|i| Piece::new(i % KINDS, random)).collect();
        }
        for (i, piece) in self.pieces.iter_mut().enumerate() {
            if (frame + i) % 14 == 0 {
                piece.steer(now, random);
            }
            piece.place = [piece.place[0] + piece.velocity[0] * now.dt, piece.place[1] + piece.velocity[1] * now.dt];
            piece.angle += piece.spin * now.dt;
        }
        self.draw(scene, now);
    }

    pub fn hide(&mut self, scene: &mut Scene) {
        if std::mem::take(&mut self.is_shown) {
            for instances in &self.meshes {
                scene.meshes[instances.mesh].is_on = false;
            }
        }
    }
}
