use std::f64::consts::PI;

use shared::js::{cos, sign, sin};

use super::shape::{Look, Point, Section, Shape, Tube, outline, paint, round_tip, section, wing_section};

/// Что шейдер делает с поверхностью.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Paint,
    Body,
    Glass,
    Blade,
    Light,
    Cloth,
}

/// Крыло: размах в одну сторону, хорда, где передний край, высота, насколько поднят кончик.
struct Wing {
    span: f64,
    chord: f64,
    front: f64,
    y: f64,
    rise: f64,
    thickness: f64,
}

const CREAM: u32 = 0xece7d8;
const RED: u32 = 0xc5281c;
const DARK: u32 = 0x1a1c1f;
const STEEL: u32 = 0x8d9298;
const TYRE: u32 = 0x141414;
const YELLOW: u32 = 0xe8b52a;
const SIDES: usize = 28;

const BODY: [Section; 9] = [
    section(3.75, 0.0, 0.8, 0.84, 2.2),
    section(3.3, 0.0, 0.84, 0.98, 2.8),
    section(2.4, 0.0, 0.87, 1.08, 3.6),
    section(1.0, 0.0, 0.88, 1.1, 4.0),
    section(-1.4, 0.0, 0.86, 1.08, 4.0),
    section(-2.6, 0.06, 0.74, 0.96, 3.4),
    section(-4.0, 0.2, 0.5, 0.72, 2.8),
    section(-5.4, 0.34, 0.28, 0.48, 2.4),
    section(-6.5, 0.44, 0.08, 0.26, 2.0),
];
const COWL: [[f64; 2]; 7] = [[3.72, 0.66], [3.72, 0.86], [4.3, 0.89], [5.0, 0.87], [5.36, 0.78], [5.48, 0.66], [5.3, 0.58]];
const COCKPIT: [Section; 5] = [
    section(3.42, 0.82, 0.5, 0.06, 2.0),
    section(3.05, 0.82, 0.82, 0.42, 2.6),
    section(2.7, 0.84, 0.96, 0.56, 3.0),
    section(2.0, 0.84, 0.96, 0.56, 3.0),
    section(1.5, 0.84, 0.72, 0.4, 3.0),
];
const FIN: [[f64; 2]; 8] =
    [[-4.3, 0.75], [-4.75, 1.5], [-5.15, 2.25], [-5.6, 2.62], [-6.15, 2.62], [-6.55, 2.2], [-6.72, 1.4], [-6.7, 0.35]];
const WING_STEPS: [f64; 15] = [-1.0, -0.985, -0.95, -0.9, -0.8, -0.6, -0.3, 0.0, 0.3, 0.6, 0.8, 0.9, 0.95, 0.985, 1.0];

/// Где винт вдоль корпуса и радиус его диска.
pub const PROPELLER: f64 = 5.78;
pub const PROPELLER_RADIUS: f64 = 1.82;
const BLADES: u32 = 4;
/// Насколько самолёт крупнее настоящего: так его проще найти в небе.
pub const SIZE: f64 = 1.25;

fn colored([r, g, b]: [f64; 3], finish: Finish) -> Look {
    [r, g, b, f64::from(finish as u8)]
}

fn look(color: u32, finish: Finish) -> Look {
    colored(paint(color), finish)
}

fn painted(color: u32) -> Look {
    look(color, Finish::Paint)
}

/// Форма самолёта. У вершины записаны цвет и вид поверхности.
pub fn plane_shape() -> Shape {
    let mut shape = Shape::default();
    body(&mut shape);
    wing(&mut shape, &Wing { span: 9.1, chord: 2.4, front: 2.0, y: 1.5, rise: 0.3, thickness: 0.13 });
    wing(&mut shape, &Wing { span: 7.1, chord: 2.0, front: 1.75, y: -0.86, rise: 0.26, thickness: 0.13 });
    shape.cuboid([0.0, 1.24, -0.85], [0.7, 0.5, 1.9], painted(CREAM));
    wing(&mut shape, &Wing { span: 3.5, chord: 1.55, front: -4.75, y: 0.6, rise: 0.0, thickness: 0.09 });
    fin(&mut shape);
    for side in [1.0, -1.0] {
        rigging(&mut shape, side);
    }
    shape.tube(Tube::new([0.0, -0.1, 5.4], [0.0, -0.55, 5.9], 0.05), painted(CREAM));
    wheel(&mut shape, [0.0, -0.62, 5.95], 0.22, 0.14);
    propeller(&mut shape);
    for (side, color) in [(-1.0, [1.0, 0.05, 0.03]), (1.0, [0.05, 1.0, 0.25])] {
        shape.cuboid([side * 9.08, 1.82, -0.95], [0.16, 0.12, 0.3], colored(color, Finish::Light));
    }
    shape.cuboid([0.0, 2.68, 5.85], [0.1, 0.12, 0.24], colored([1.0, 0.95, 0.85], Finish::Light));
    shape
}

fn hull(shape: &mut Shape, sections: &[Section], look: Look) {
    let rows: Vec<Vec<Point>> = sections.iter().map(|&section| outline(section, SIDES)).collect();
    shape.surface(&rows, |_, _| look, true);
}

fn body(shape: &mut Shape) {
    hull(shape, &BODY, look(CREAM, Finish::Body));
    hull(shape, &COWL.map(|[at, size]| section(at, 0.0, size, size, 2.0)), painted(RED));
    shape.face(&outline(section(5.2, 0.0, 0.62, 0.62, 2.0), SIDES), painted(DARK));
    for i in 0..9 {
        let angle = f64::from(i) / 9.0 * 2.0 * PI;
        let (s, c) = (sin(angle), cos(angle));
        shape.tube(Tube::new([s * 0.2, c * 0.2, -5.22], [s * 0.54, c * 0.54, -5.22], 0.075).sides(5), painted(STEEL));
    }
    hull(shape, &COCKPIT, look(CREAM, Finish::Glass));
}

/// Крыло от кончика до кончика: у края хорда скругляется, концы красные.
fn wing(shape: &mut Shape, &Wing { span, chord, front, y, rise, thickness }: &Wing) {
    let profile = wing_section(thickness, 9);
    let row = |share: f64| -> Vec<Point> {
        let size = chord * round_tip(share);
        let point =
            |&[along, up]: &[f64; 2]| [share * span, y + share.abs() * rise + up * size, -(front - (chord - size) * 0.4) + along * size];
        profile.iter().map(point).collect()
    };
    let color = |row: usize, _| look(if WING_STEPS[row].abs() > 0.89 { RED } else { CREAM }, Finish::Cloth);
    shape.surface(&WING_STEPS.map(row), color, true);
}

fn fin(shape: &mut Shape) {
    for side in [1.0, -1.0] {
        let mut points = FIN.map(|[at, y]| [side * 0.055, y, -at]);
        if side < 0.0 {
            points.reverse();
        }
        shape.face(&points, painted(RED));
    }
    let edge = FIN.map(|[at, y]| {
        let middle = [0.0, y + 0.05, -at + 0.05 * sign(-5.6 - at)];
        vec![[-0.055, y, -at], middle, [0.055, y, -at]]
    });
    shape.surface(&edge, |_, _| painted(RED), false);
}

fn strut(shape: &mut Shape, side: f64) {
    const PLATE: [[f64; 2]; 5] = [[-0.72, 0.62], [-0.45, 0.24], [0.45, 0.16], [1.3, 0.24], [1.62, 0.66]];
    for face in [-1.0, 1.0] {
        let row = |[y, half]: [f64; 2]| {
            let point = |k: f64| [side * 5.5 + face * if k == 0.0 { 0.05 } else { 0.0 }, y, -0.75 + k * half * face];
            [-1.0, 0.0, 1.0].map(point).to_vec()
        };
        shape.surface(&PLATE.map(row), |_, _| painted(CREAM), false);
    }
}

fn wheel(shape: &mut Shape, [x, y, z]: Point, radius: f64, width: f64) {
    shape.tube(Tube::new([x - width / 2.0, y, z], [x + width / 2.0, y, z], radius).sides(14), painted(TYRE));
    let hub = Tube::new([x - width / 2.0 - 0.02, y, z], [x + width / 2.0 + 0.02, y, z], radius * 0.5);
    shape.tube(hub.sides(10), painted(STEEL));
}

/// Стойки, растяжки и шасси с одной стороны.
fn rigging(shape: &mut Shape, side: f64) {
    strut(shape, side);
    for z in [-1.4, -0.2] {
        shape.tube(Tube::new([side * 0.8, -0.8, z], [side * 5.4, 1.62, z], 0.018).sides(3), painted(DARK));
        shape.tube(Tube::new([side * 0.4, 1.45, z], [side * 5.4, -0.68, z], 0.018).sides(3), painted(DARK));
    }
    shape.tube(Tube::new([side * 0.35, 0.3, 5.1], [side * 2.0, 0.58, 5.4], 0.035).sides(5), painted(CREAM));
    shape.tube(Tube::new([side * 0.6, -0.9, -1.7], [side * 1.45, -2.05, -1.9], 0.09).sides(7), painted(CREAM));
    shape.tube(Tube::new([side * 0.6, -0.9, -0.3], [side * 1.42, -2.02, -1.85], 0.06), painted(CREAM));
    wheel(shape, [side * 1.62, -2.1, -1.9], 0.46, 0.28);
    shape.tube(Tube::new([side * 0.62, -0.55, -3.9], [side * 0.68, -0.72, -2.9], 0.09).sides(7), painted(DARK));
}

fn propeller(shape: &mut Shape) {
    const STEPS: [[f64; 2]; 6] = [[0.12, 0.05], [0.5, 0.12], [1.1, 0.14], [1.55, 0.13], [1.62, 0.13], [1.8, 0.09]];
    let tip = -PROPELLER - 0.1;
    shape.tube(Tube::new([0.0, 0.0, -5.2], [0.0, 0.0, tip], 0.13).sides(10), look(STEEL, Finish::Blade));
    shape.tube(Tube::new([0.0, 0.0, tip], [0.0, 0.0, -PROPELLER - 0.42], 0.17).sides(12).end(0.02), look(RED, Finish::Blade));
    for i in 0..BLADES {
        let angle = f64::from(i) / f64::from(BLADES) * 2.0 * PI;
        let (s, c) = (sin(angle), cos(angle));
        let at = |along: f64, wide: f64, z: f64| [s * along + c * wide, c * along - s * wide, -PROPELLER + z];
        let rows = STEPS.map(|[along, half]| vec![at(along, -half, 0.06), at(along, 0.0, -0.03), at(along, half, -0.06)]);
        shape.surface(&rows, |row, _| look(if row > 3 { YELLOW } else { DARK }, Finish::Blade), false);
    }
}
