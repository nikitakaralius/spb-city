use gpu::scene::{Attribute, Buffer, Geometry, Uniforms};
use gpu::shaders::car::shaders::{SKID_FRAG, SKID_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::js::hypot;
use shared::math::Vec3;

const LIMIT: usize = 900;
const HALF_WIDTH: f64 = 0.12;
const SHORTEST: f64 = 0.22;
const LONGEST: f64 = 4.0;

/// Где след колеса закончился: точка, два края и чернота.
#[derive(Clone, Copy, Debug)]
struct Tail {
    point: Vec3,
    edges: [Vec3; 2],
    strength: f64,
}

/// Следы шин: четырёхугольники по кругу, новые заменяют самые старые.
#[derive(Clone, Debug)]
pub struct SkidMarks {
    /// Четыре угла на след: x, y, z.
    pub corners: Vec<f32>,
    /// Чернота и время у каждого угла.
    pub marks: Vec<f32>,
    next: usize,
    tails: [Option<Tail>; 4],
    changed: Vec<usize>,
}

impl Default for SkidMarks {
    fn default() -> Self {
        Self { corners: vec![0.0; LIMIT * 12], marks: vec![0.0; LIMIT * 8], next: 0, tails: [None; 4], changed: Vec::new() }
    }
}

impl SkidMarks {
    fn draw(&mut self, from: &Tail, to: &Tail, time: f64) {
        let corners = [from.edges[0], from.edges[1], to.edges[1], to.edges[0]].map(Vec3::to_array).concat();
        let marks = [from.strength, time, from.strength, time, to.strength, time, to.strength, time];
        for (corner, value) in self.corners[self.next * 12..].iter_mut().zip(corners) {
            *corner = value as f32;
        }
        for (mark, value) in self.marks[self.next * 8..].iter_mut().zip(marks) {
            *mark = value as f32;
        }
        self.changed.push(self.next);
        self.next = (self.next + 1) % LIMIT;
    }

    /// Ведёт след колеса `wheel`. `side`: куда смотрит ось, `strength` ноль: колесо не скользит.
    pub fn skid(&mut self, wheel: usize, point: Vec3, side: Vec3, strength: f64, time: f64) {
        if strength == 0.0 {
            self.tails[wheel] = None;
            return;
        }
        let tail = self.tails[wheel];
        let length = tail.map_or(f64::INFINITY, |tail| hypot(&(point - tail.point).to_array()));
        if length < SHORTEST {
            return;
        }
        let edge = |sign: f64| {
            let shift = |at: f64, side: f64| at + sign * side * HALF_WIDTH;
            Vec3::new(shift(point.x, side.x), shift(point.y, side.y), shift(point.z, side.z))
        };
        let head = Tail { point, edges: [edge(1.0), edge(-1.0)], strength };
        self.tails[wheel] = Some(head);
        if let Some(tail) = tail.filter(|_| length < LONGEST) {
            self.draw(&tail, &head, time);
        }
    }

    fn take_changed(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.changed)
    }
}

/// Сетка следов в сцене.
pub struct SkidLayer {
    pub mesh: MeshKey,
    corners: Buffer,
    marks: Buffer,
}

impl SkidLayer {
    pub fn new(scene: &mut Scene) -> Self {
        let corners = Buffer::vertices(vec![0f32; LIMIT * 12], 3);
        let marks = Buffer::vertices(vec![0f32; LIMIT * 8], 2);
        let index: Vec<u16> = (0..LIMIT as u16).flat_map(|mark| [0, 1, 2, 0, 2, 3].map(|corner| mark * 4 + corner)).collect();
        let geometry =
            Geometry::new().with("position", Attribute::new(corners.clone())).with("aT", Attribute::new(marks.clone())).with_index(index);
        let geometry = scene.store.add_geometry(geometry);
        let options = MaterialOptions {
            is_transparent: true,
            depth_write: false,
            casts_shadow: false,
            is_reflected: false,
            render_order: 3.0,
            ..MaterialOptions::default()
        };
        let mesh = scene.add_mesh(geometry, (SKID_VERT, SKID_FRAG), &Uniforms::new(), &options);
        Self { mesh, corners, marks }
    }

    /// Отправляет в видеокарту только новые следы.
    pub fn show(&self, skid: &mut SkidMarks) {
        for mark in skid.take_changed() {
            self.corners.write(mark * 12, &skid.corners[mark * 12..][..12]);
            self.marks.write(mark * 8, &skid.marks[mark * 8..][..8]);
        }
    }
}
