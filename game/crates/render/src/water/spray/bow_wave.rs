use super::Moment;
use super::drops::{Drop, Drops};
use super::points::add_hidden;
use crate::materials::MaterialOptions;
use crate::scene::Scene;
use crate::water::WaterViewer;
use gpu::scene::{Attribute, Geometry, Node, NodeKey, Uniform, Uniforms};
use gpu::shaders::engine::page::water::spray::shaders::{BOW_WAVE_FRAG, BOW_WAVE_VERT};
use shared::js;
use shared::math::Vec4;
use shared::random::Random;

const ROWS: u16 = 30;
const COLUMNS: u16 = 8;
/// После стольких метров узор пены начинается сначала.
const PATTERN: f64 = 977.0;

fn bow_mesh() -> Geometry {
    let (mut places, mut indices) = (Vec::<f32>::new(), Vec::<u16>::new());
    for (half, side) in [-1f32, 1.0].into_iter().enumerate() {
        for i in 0..ROWS {
            for j in 0..COLUMNS {
                let a = (half as u16 * ROWS + i) * COLUMNS + j;
                let (along, up) = (f64::from(i) / f64::from(ROWS - 1), f64::from(j) / f64::from(COLUMNS - 1));
                places.extend([along as f32, up as f32, side]);
                if i < ROWS - 1 && j < COLUMNS - 1 {
                    indices.extend([a, a + 1, a + COLUMNS, a + 1, a + COLUMNS + 1, a + COLUMNS]);
                }
            }
        }
    }
    Geometry::new().with("position", Attribute::vertices(places, 3)).with_index(indices)
}

fn hull_half_width(z: f64) -> f64 {
    1.24 * js::clamp((3.8 - z) / 3.0, 0.0, 1.0).sqrt()
}

/// Куда и как быстро идёт катер в этом кадре.
struct Course {
    speed: f64,
    /// доля от полного хода
    share: f64,
    sin: f64,
    cos: f64,
    /// где у корпуса гребень и на какой он высоте
    crest: f64,
    water: f64,
}

/// Бурун и брызги у носа катера.
#[derive(Debug)]
pub(super) struct BowWave {
    pub node: NodeKey,
    pub is_on: bool,
    /// место катера, курс и пройденный путь
    place: Uniform,
    /// доля скорости, поворот, гребень, высота воды
    shape: Uniform,
    last_heading: f64,
    turn: f64,
    travelled: f64,
    /// дробная часть капель, не вылетевших в прошлом кадре
    carry: f64,
}

impl BowWave {
    pub fn new(scene: &mut Scene) -> Self {
        let (place, shape) = (Uniform::new(Vec4::new(0.0, 0.0, 0.0, 1.0)), Uniform::new(Vec4::new(0.0, 0.0, 0.0, 1.0)));
        let uniforms = Uniforms::new().with_shared("uB", &place).with_shared("uC", &shape);
        let options = MaterialOptions { is_transparent: true, depth_write: false, ..MaterialOptions::default() };
        let material = scene.create_material((BOW_WAVE_VERT, BOW_WAVE_FRAG), &uniforms, &options);
        let geometry = scene.store.add_geometry(bow_mesh());
        let node = add_hidden(scene, Node::mesh(geometry, material), 4.0);
        Self { node, is_on: false, place, shape, last_heading: 0.0, turn: 0.0, travelled: 0.0, carry: 0.0 }
    }

    fn side_drop(&self, course: &Course, viewer: &WaterViewer, is_foam: bool, random: &mut dyn Random) -> Drop {
        let &Course { speed, share, sin, cos, crest, water } = course;
        let side = if random.unit() < 0.5 + self.turn * 0.3 { -1.0 } else { 1.0 };
        let along = 0.12 + random.unit() * 0.6;
        let z = crest - along * 6.4;
        let boost = js::max(0.0, 1.0 + side * -self.turn * 0.8);
        let offset = hull_half_width(z) + (0.55 + 3.1 * along) * share * boost * 0.6;
        let (side_x, side_y) = (cos * side, -sin * side);
        let side_speed = (1.6 + 2.4 * share) * boost;
        let east = side_x * side_speed * (0.6 + random.unit() * 0.8) + sin * speed * 0.4;
        let rise = (1.2 + random.unit() * 3.3) * (0.4 + 0.6 * share) * boost;
        let north = side_y * side_speed * (0.6 + random.unit() * 0.8) + cos * speed * 0.4;
        Drop {
            place: [viewer.x + sin * z + side_x * offset, viewer.y + cos * z + side_y * offset],
            height: water + 0.12 + 0.5 * share * boost * (1.0 - along),
            velocity: [east, north],
            rise,
            size: if is_foam { 0.2 + random.unit() * 0.3 } else { 0.014 + random.unit() * random.unit() * 0.05 },
        }
    }

    /// Ход катера быстрее 2,5 м/с.
    pub fn sail(&mut self, now: &Moment, speed: f64, drops: &mut Drops, random: &mut dyn Random) {
        let &Moment { dt, level, sea, viewer, .. } = now;
        let heading = viewer.boat_yaw.unwrap_or(0.0);
        let (sin, cos) = (js::sin(heading), js::cos(heading));
        let share = js::min(1.0, (speed - 2.5) / 11.0);
        let planing = js::clamp((speed - 4.0) / 9.0, 0.0, 1.0);
        let change = heading - self.last_heading;
        let turn_rate = js::atan2(js::sin(change), js::cos(change)) / js::or(dt, 1.0);
        self.last_heading = heading;
        self.turn += (js::clamp(turn_rate, -1.0, 1.0) - self.turn) * js::min(1.0, dt * 5.0);
        self.travelled = (self.travelled + speed * dt) % PATTERN;
        let crest = 2.5 - planing * 1.5;
        let water = level + sea.height(viewer.x + sin * crest, viewer.y + cos * crest);
        self.place.set(Vec4::new(viewer.x, -viewer.y, heading, self.travelled));
        self.shape.set(Vec4::new(share, self.turn, crest, water));
        let course = Course { speed, share, sin, cos, crest, water };
        self.carry += dt * (20.0 + 230.0 * share);
        let count = (self.carry as u32).min(18);
        self.carry -= f64::from(count);
        for left in (1..=count).rev() {
            let drop = self.side_drop(&course, viewer, left % 6 == 0, random);
            drops.add(&drop);
        }
        if share > 0.5 && random.unit() < dt * 26.0 {
            let across = (random.unit() - 0.5) * 1.1;
            drops.add(&Drop {
                place: [viewer.x - sin * 4.0 + cos * across, viewer.y - cos * 4.0 - sin * across],
                height: level + 0.1,
                velocity: [-sin * 1.2 + sin * speed * 0.25, -cos * 1.2 + cos * speed * 0.25],
                rise: 1.0 + random.unit() * 1.7,
                size: if random.unit() < 0.4 { 0.2 + random.unit() * 0.25 } else { 0.03 + random.unit() * 0.05 },
            });
        }
    }

    pub fn rest(&mut self, viewer: &WaterViewer) {
        self.last_heading = viewer.boat_yaw.unwrap_or(0.0);
    }
}
