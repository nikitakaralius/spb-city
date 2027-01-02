use super::city_lights::{DECK, ORANGE, RED, RIB, WARM};
use shared::js;
use shared::math::{Mat4, Vec3};
use std::f64::consts::PI;

const LAKHTA_HEIGHT: f64 = 462.;
const TV_TOWER: [f64; 2] = [286.8, 4177.3];

/// Крыло разводного моста: петля и половины сторон вдоль и поперёк.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeafEdges {
    pub hinge: Vec3,
    pub along: Vec3,
    pub across: Vec3,
}

/// Высокие места, на которых горят огни.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TowerLandmarks {
    /// Лахта-центр: место на карте и поворот в градусах
    pub lakhta: [f64; 3],
    /// верхушки: x, y, высота
    pub tips: Vec<[f64; 3]>,
    pub leaves: Vec<LeafEdges>,
}

/// Огни башен, шпилей и мостов. Огни крыльев лежат в конце и едут за крыльями.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TowerLights {
    /// место в мире
    pub places: Vec<f32>,
    /// вид, мигание, размер, ноль
    pub looks: Vec<u8>,
    /// огни крыльев: номер крыла и место на нём
    leaf_lights: Vec<(usize, Vec3)>,
}

fn lakhta_radius(height: f64) -> f64 {
    let t = height / LAKHTA_HEIGHT;
    js::max(0.25, 31. * (1. - js::pow(t, 1.75)) * (1. + 0.1 * js::sin(js::min(1., t * 2.) * PI))) * 1.03 + 0.5
}

/// Насколько телебашня широка на этой высоте.
fn tv_tower_radius(height: f64) -> f64 {
    30. * js::pow(1. - height / 205., 1.25)
}

impl TowerLights {
    pub fn new(landmarks: &TowerLandmarks) -> Self {
        let mut lights = Self::default();
        lights.add_lakhta(landmarks.lakhta);
        lights.add_tv_tower();
        for (i, &[x, y, height]) in landmarks.tips.iter().enumerate() {
            lights.add(x, y, height, RED, i as f64 * 0.37 % 1., 0.8);
        }
        for (i, leaf) in landmarks.leaves.iter().enumerate() {
            lights.add_leaf(i, leaf);
        }
        lights
    }

    pub fn count(&self) -> usize {
        self.places.len() / 3
    }

    fn add(&mut self, x: f64, y: f64, height: f64, kind: f64, phase: f64, size: f64) {
        self.places.extend([x, height, -y].map(|number| number as f32));
        self.looks.extend([kind, phase * 255., size * 255. / 2., 0.].map(js::to_u8));
    }

    fn add_lakhta(&mut self, [tower_x, tower_y, turn]: [f64; 3]) {
        let (cos, sin) = (js::cos(turn * PI / 180.), js::sin(turn * PI / 180.));
        let mut add = |rib: f64, height: f64, gap: f64, kind, phase, size| {
            let angle = rib / 5. * PI * 2. + height * PI / 2. / LAKHTA_HEIGHT;
            let radius = lakhta_radius(height) + gap;
            let (dx, dy) = (radius * js::cos(angle), radius * js::sin(angle));
            self.add(tower_x + dx * cos + dy * sin, tower_y + dx * sin - dy * cos, height, kind, phase, size);
        };
        for rib in (0..5).map(f64::from) {
            for height in (4..452).step_by(5).map(f64::from) {
                add(rib, height, 0., RIB, rib / 5., 0.7);
            }
        }
        for height in [120., 240., 350.] {
            for rib in (0..5).map(f64::from) {
                add(rib, height, 0.6, RED, 0.2, 0.9);
            }
        }
        self.add(tower_x, tower_y, 463.5, RED, 0.2, 1.2);
    }

    fn add_tv_tower(&mut self) {
        let mut add = |side: u32, radius: f64, height: f64, kind, phase, size| {
            let angle = f64::from(side) * PI / 3.;
            let (x, y) = (TV_TOWER[0] + js::cos(angle) * radius, TV_TOWER[1] + js::sin(angle) * radius);
            self.add(x, y, height, kind, phase, size);
        };
        for height in [62., 121., 180., 238., 275., 310.] {
            let radius = match height {
                ..180. => tv_tower_radius(height) + 2.8,
                ..240. => 3.6,
                _ => 0.7,
            };
            for side in 0..if height > 270. { 1 } else { 6 } {
                add(side, radius, height, RED, 0.6, 0.9);
            }
        }
        for side in 0..6 {
            for height in (6..196).step_by(7).map(f64::from) {
                let radius = if height < 180. { tv_tower_radius(height) + 2.4 } else { 3.4 } + 0.45;
                add(side, radius, height, if height < 120. { WARM } else { ORANGE }, 0.4, 0.5);
            }
        }
    }

    /// Огни по краям крыла: жёлтые вдоль, красные на конце.
    fn add_leaf(&mut self, leaf: usize, LeafEdges { hinge, along, across }: &LeafEdges) {
        let mut add = |t: f64, side: f64, kind, phase| {
            let x = hinge.x + along.x * t + across.x * side;
            let z = hinge.z + along.z * t + across.z * side;
            self.leaf_lights.push((leaf, Vec3::new(x, hinge.y + 0.35, z)));
            self.add(0., 0., 0., kind, phase, 0.5);
        };
        for t in (0..=16).map(|step| f64::from(step) / 16.) {
            for side in [1., -1.] {
                add(t, side, DECK, 0.5);
            }
        }
        for step in 0..=8 {
            add(1., -1. + f64::from(step) * 0.25, RED, 0.1);
        }
    }

    /// С какой вершины начинаются огни крыльев.
    pub fn first_leaf_light(&self) -> usize {
        self.count() - self.leaf_lights.len()
    }

    /// Места огней крыльев, когда крылья стоят так.
    pub fn leaf_places(&self, leaves: &[Mat4]) -> Vec<f32> {
        let place = |&(leaf, place): &(usize, Vec3)| leaves[leaf].transform_point(place).to_array().map(|number| number as f32);
        self.leaf_lights.iter().flat_map(place).collect()
    }
}
