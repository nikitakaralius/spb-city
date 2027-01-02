use gpu::shaders::battle::air::shaders::{PLANE_FRAG, PLANE_VERT};
use gpu::shaders::jet::PLUME_FRAG;
use render::materials::MaterialOptions;
use render::scene::Scene;

use super::JetPose;
use crate::battle::air::shape::{Look, Point, Section, Shape, Tube, outline, paint, section};
use crate::shots::{Instance, InstanceLayer};

const LIMIT: usize = 64;
const PAINTED: f64 = 0.0;
const GLASS: f64 = 2.0;
const LIGHT: f64 = 4.0;

const fn round_section(at: f64, y: f64, width: f64, height: f64) -> Section {
    section(at, y, width, height, 2.0)
}

const HULL: [Section; 8] = [
    round_section(8.0, 0.0, 0.015, 0.015),
    round_section(5.5, 0.0, 0.52, 0.51),
    round_section(3.0, 0.0, 0.82, 0.83),
    round_section(1.0, 0.0, 1.12, 0.94),
    round_section(-2.0, 0.0, 1.15, 0.91),
    round_section(-5.0, 0.0, 0.9, 0.85),
    round_section(-6.0, 0.0, 0.78, 0.78),
    round_section(-6.8, 0.0, 0.7, 0.7),
];
const CANOPY: [Section; 5] = [
    round_section(4.8, 0.51, 0.04, 0.04),
    round_section(3.6, 0.7, 0.54, 0.54),
    round_section(2.6, 0.76, 0.61, 0.65),
    round_section(1.3, 0.8, 0.48, 0.45),
    round_section(0.4, 0.82, 0.1, 0.1),
];
const INTAKE: [Section; 4] = [
    round_section(2.2, -0.58, 0.64, 0.42),
    round_section(1.9, -0.58, 0.79, 0.54),
    round_section(-1.0, -0.35, 0.85, 0.6),
    round_section(-3.0, -0.15, 0.48, 0.4),
];

fn coat(color: u32, kind: f64) -> Look {
    let [r, g, b] = paint(color);
    [r, g, b, kind]
}

struct Coats {
    shell: Look,
    dark: Look,
    silver: Look,
    stripe: Look,
    fire: Look,
}

impl Coats {
    fn new() -> Self {
        Self {
            shell: coat(0x8597a7, PAINTED),
            dark: coat(0x283847, PAINTED),
            silver: coat(0xc5d3da, PAINTED),
            stripe: coat(0xef5221, PAINTED),
            fire: coat(0xff6426, LIGHT),
        }
    }
}

fn hull(shape: &mut Shape, sections: &[Section], colors: &[Look]) {
    let ring = |&section: &Section| -> Vec<Point> { outline(section, 24).into_iter().rev().collect() };
    shape.surface(&sections.iter().map(ring).collect::<Vec<_>>(), |row, _| colors[row], true);
}

fn wings(shape: &mut Shape, side: f64, coats: &Coats) {
    let &Coats { shell, dark, silver, stripe, .. } = coats;
    let mut wing = |points: &[[f64; 2]], y: f64, color: Look| {
        shape.face(&points.iter().map(|[x, z]| [side * x, y, *z]).collect::<Vec<_>>(), color);
    };
    wing(&[[0.65, -3.0], [1.6, -0.9], [5.5, 2.6], [5.5, 3.6], [0.7, 3.2]], 0.0, shell);
    wing(&[[1.0, -1.65], [5.5, 2.58], [5.5, 2.94], [1.0, -1.1]], 0.02, dark);
    wing(&[[4.8, 2.0], [5.4, 2.56], [5.4, 3.6], [4.8, 3.55]], 0.04, stripe);
    wing(&[[0.55, 3.8], [3.3, 5.65], [3.25, 6.6], [0.5, 6.0]], 0.0, silver);
    shape.tube(Tube::new([side * 5.5, 0.0, 1.75], [side * 5.5, 0.0, 3.85], 0.095), dark);
    shape.cuboid([side * 5.5, 0.07, 3.5], [0.14, 0.12, 0.26], coat(if side < 0.0 { 0xff2614 } else { 0x1aff8b }, LIGHT));
    let middle = [side * 2.45, -0.2, -0.5];
    shape.tube(Tube::new(middle, [side * 2.45, -0.2, 3.6], 0.15).sides(10).end(0.12), silver);
    shape.tube(Tube::new(middle, [side * 2.45, -0.2, -1.25], 0.15).sides(10).end(0.01), dark);
}

/// У киля есть толщина, иначе в погоне он исчезает при виде сзади.
fn fin(shape: &mut Shape, &Coats { dark, silver, stripe, .. }: &Coats) {
    shape.face(&[[-0.18, 0.45, 5.85], [0.18, 0.45, 5.85], [0.06, 3.75, 6.0], [-0.06, 3.75, 6.0]], dark);
    for side in [-1.0, 1.0] {
        shape.face(&[[side * 0.18, 0.45, 1.8], [side * 0.06, 3.7, 5.0], [side * 0.06, 3.7, 6.0], [side * 0.18, 0.45, 5.85]], dark);
        shape.tube(Tube::new([side * 0.75, 0.5, 3.2], [side * 0.48, 0.55, 5.65], 0.11).sides(10).end(0.08), silver);
        shape.tube(Tube::new([side * 1.85, -0.18, 1.55], [side * 1.85, -0.18, 3.46], 0.22).sides(12).end(0.15), dark);
    }
    shape.cuboid([0.0, 3.84, 5.63], [0.15, 0.25, 0.8], stripe);
}

/// Форма истребителя. Сечения идут от носа к соплу.
pub fn jet_shape() -> Shape {
    let mut shape = Shape::default();
    let coats = Coats::new();
    let &Coats { shell, dark, silver, fire, .. } = &coats;
    hull(&mut shape, &HULL, &[dark, dark, shell, shell, shell, shell, dark, dark]);
    hull(&mut shape, &CANOPY, &[coat(0x214560, GLASS); 5]);
    hull(&mut shape, &INTAKE, &[dark, silver, shell, shell]);
    shape.cuboid([0.0, -0.66, -2.2], [1.12, 0.48, 0.1], dark);
    for side in [-1.0, 1.0] {
        wings(&mut shape, side, &coats);
    }
    fin(&mut shape, &coats);
    shape.tube(Tube::new([0.0, 0.0, 6.78], [0.0, 0.0, 6.91], 0.66).sides(24), dark);
    shape.tube(Tube::new([0.0, 0.0, 6.92], [0.0, 0.0, 7.25], 0.54).sides(20).end(0.42), fire);
    shape
}

/// Пламя форсажа.
pub fn flame_shape() -> Shape {
    let mut shape = Shape::default();
    shape.tube(Tube::new([0.0, 0.0, 7.0], [0.0, 0.0, 10.8], 0.54).sides(16).end(0.01), coat(0x599bff, LIGHT));
    shape.tube(Tube::new([0.0, 0.0, 7.0], [0.0, 0.0, 9.0], 0.62).sides(16).end(0.04), Coats::new().fire);
    shape
}

/// Рисует истребители и пламя тех, кто на форсаже. Сетки собираются, когда появился первый.
#[derive(Default)]
pub struct JetLayers(Option<[InstanceLayer; 2]>);

impl JetLayers {
    pub fn show(&mut self, scene: &mut Scene, poses: &[JetPose]) {
        if self.0.is_none() && poses.is_empty() {
            return;
        }
        let [bodies, flames] = self.0.get_or_insert_with(|| {
            let options = MaterialOptions {
                defines: crate::battle::air::blade_defines(),
                casts_shadow: false,
                is_reflected: false,
                ..MaterialOptions::default()
            };
            let clear = MaterialOptions { is_transparent: true, depth_write: false, ..options.clone() };
            [
                InstanceLayer::new(scene, jet_shape().geometry(), LIMIT, (PLANE_VERT, PLANE_FRAG), &options),
                InstanceLayer::new(scene, flame_shape().geometry(), LIMIT, (PLANE_VERT, PLUME_FRAG), &clear),
            ]
        });
        let instance = |pose: &JetPose| -> Instance { [[pose.x, pose.height, -pose.y, pose.yaw], [1.0, pose.bank, pose.pitch, 0.0]] };
        bodies.show(scene, &poses.iter().map(instance).collect::<Vec<_>>());
        flames.show(scene, &poses.iter().filter(|pose| pose.is_boosted).map(instance).collect::<Vec<_>>());
    }
}
