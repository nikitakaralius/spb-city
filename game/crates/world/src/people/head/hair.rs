use std::f64::consts::PI;
use std::sync::LazyLock;

use shared::js::{cos, max, min, or, pow, sin};
use shared::math::{clamp, length3, lerp};

use super::{Face, HEAD_BONES, hash_noise, head_angle, skull_point};
use crate::people::body::outfit::{BodyOptions, HairStyle};
use crate::people::mesh_builder::{
    BoneSource, Bones, Ends, Material, Paint, PersonMesh, Ring, SkinPoint, Slot, Spline, at, bump, cross, paint, ring, smooth_step,
};

/// Держатся ли волосы на голове или спадают на спину.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HairBones {
    Head,
    Falling,
}

impl BoneSource for HairBones {
    fn bones(&self, point: &SkinPoint) -> Bones {
        match self {
            Self::Head => HEAD_BONES,
            Self::Falling => [1.0, 2.0, smooth_step(1.47, 1.57, point[1])],
        }
    }
}

const HAIR: Paint = paint(Slot::Hair, Material::Hair);

fn lifted_point(face: &Face, y: f64, angle: f64, offset: f64) -> [f64; 3] {
    let y = min(y, 1.822);
    let [x, _, z, _] = skull_point(clamp(y, 1.6, 1.822), angle, face);
    let rise = (max(y, 1.62) - 1.7) * 0.9;
    let length = or(length3(x, rise, z), 1.0);
    [x + x / length * offset, y + rise / length * offset, z + z / length * offset]
}

/// Как лежит прядь: точка, высота, угол, градусы.
type Fall<'a> = dyn Fn([f64; 3], f64, f64, f64) -> [f64; 3] + 'a;

/// Оболочка волос или шапки на черепе от макушки до нижнего края.
pub struct HairShell<'a> {
    pub sides: usize,
    pub rows: usize,
    pub top: f64,
    pub bones: HairBones,
    /// Высота края по углу в градусах от лица и в радианах.
    pub edge: &'a dyn Fn(f64, f64) -> f64,
    /// Толщина: градусы, доля пути от макушки до края, угол.
    pub thickness: &'a dyn Fn(f64, f64, f64) -> f64,
    pub shade: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
    /// Как волосы ниже щёк ложатся на плечи: точка, высота, угол, градусы.
    pub fall: Option<&'a Fall<'a>>,
}

impl<'a> HairShell<'a> {
    pub fn new(sides: usize, rows: usize, edge: &'a dyn Fn(f64, f64) -> f64, thickness: &'a dyn Fn(f64, f64, f64) -> f64) -> Self {
        Self { sides, rows, top: 1.823, bones: HairBones::Head, edge, thickness, shade: None, fall: None }
    }

    fn point(&self, face: &Face, t: f64, angle: f64) -> SkinPoint {
        let degrees = min(angle, 2.0 * PI - angle) * 180.0 / PI;
        let drop = self.top - (self.edge)(degrees, angle);
        let y = if t < 0.35 { self.top - drop * 0.3 * pow(t / 0.35, 1.9) } else { self.top - drop * (0.3 + 0.7 * (t - 0.35) / 0.65) };
        let offset = (self.thickness)(degrees, t, angle) + max(0.0, self.top - 1.823) * smooth_step(0.7, 0.2, t);
        let mut point = lifted_point(face, y, angle, offset);
        if let Some(fall) = self.fall
            && y < 1.66
        {
            point = fall(point, y, angle, degrees);
        }
        let [x, y, z] = point;
        [x, y, z, self.shade.map_or(1.0, |shade| shade(degrees, t, angle))]
    }
}

pub fn add_hair_shell(mesh: &mut PersonMesh, face: &Face, paint: Paint, shell: &HairShell) {
    let rings: Vec<Ring> = (0..=shell.rows)
        .map(|row| {
            let t = row as f64 / shell.rows as f64;
            (0..shell.sides).map(|k| shell.point(face, t, head_angle(k, shell.sides))).collect()
        })
        .collect();
    mesh.skin(&rings, paint, shell.bones, Ends::CapStart);
}

/// Плавная высота края по градусам от лица.
pub fn edge_of(keys: &[[f64; 2]]) -> impl Fn(f64, f64) -> f64 + use<> {
    let spline = Spline::<2, 1>::new(keys);
    move |degrees, _| spline.at(degrees)[0]
}

/// Линия роста коротких волос.
pub fn short_hairline(degrees: f64) -> f64 {
    static HAIRLINE: LazyLock<Spline<2, 1>> = LazyLock::new(|| {
        Spline::new(&[
            [0.0, 1.766],
            [22.0, 1.768],
            [36.0, 1.764],
            [50.0, 1.742],
            [60.0, 1.712],
            [70.0, 1.694],
            [80.0, 1.69],
            [86.0, 1.712],
            [96.0, 1.727],
            [112.0, 1.722],
            [126.0, 1.67],
            [145.0, 1.625],
            [180.0, 1.612],
        ])
    });
    HAIRLINE.at(degrees)[0]
}

/// Узел пряди: место, ширина, толщина.
type StrandNode = [f64; 5];

fn node([x, y, z]: [f64; 3], width: f64, thickness: f64) -> StrandNode {
    [x, y, z, width, thickness]
}

/// Одна прядь полоской по пути.
fn add_strand(mesh: &mut PersonMesh, path: &[StrandNode], bones: HairBones) {
    let rings: Vec<Ring> = path
        .iter()
        .enumerate()
        .map(|(i, &[x, y, z, width, thickness])| {
            let (previous, next) = (path[i.saturating_sub(1)], path[(i + 1).min(path.len() - 1)]);
            let tangent = [next[0] - previous[0], next[1] - previous[1], next[2] - previous[2]];
            let outward = [x, (y - 1.7) * 0.7, z];
            let length = or(length3(outward[0], outward[1], outward[2]), 1.0);
            let outward = outward.map(|part| part / length);
            let side = cross(tangent, outward);
            let length = or(length3(side[0], side[1], side[2]), 1.0);
            let side = side.map(|part| part / length * width);
            vec![
                [x - side[0], y - side[1], z - side[2], 0.72],
                at(x + outward[0] * thickness, y + outward[1] * thickness, z + outward[2] * thickness),
                [x + side[0], y + side[1], z + side[2], 0.72],
            ]
        })
        .collect();
    mesh.skin(&rings, HAIR, bones, Ends::Strip);
}

/// Прядь по черепу: градусы от лица, высота, отступ.
fn add_scalp_strand(mesh: &mut PersonMesh, face: &Face, nodes: &[[f64; 3]], width: f64) {
    let path: Vec<StrandNode> = nodes
        .iter()
        .enumerate()
        .map(|(i, &[degrees, y, offset])| {
            let t = i as f64 / (nodes.len() - 1) as f64;
            node(
                lifted_point(face, y, degrees * PI / 180.0, offset),
                width * if i > 0 { 1.0 - 0.85 * t * t } else { 0.6 },
                width * 0.4 * (1.0 - t * 0.8),
            )
        })
        .collect();
    add_strand(mesh, &path, HairBones::Head);
}

/// Причёска под убором, когда она не названа.
pub fn style_under_hat(person: &BodyOptions) -> HairStyle {
    person.style.unwrap_or(if person.has_long_hair {
        HairStyle::Long
    } else if person.is_female {
        HairStyle::Bob
    } else {
        HairStyle::Short
    })
}

/// Случайные числа одной головы: пучки, неровный край, разброс прядей.
#[derive(Clone, Copy)]
struct Locks {
    seed: f64,
    is_low_detail: bool,
}

impl Locks {
    fn clump(self, angle: f64, t: f64) -> f64 {
        sin(angle * 4.5 + self.seed + t * 2.0).abs()
    }

    fn shade(self, t: f64, angle: f64) -> f64 {
        0.72 + 0.28 * self.clump(angle, t)
    }

    fn jag(self, angle: f64) -> f64 {
        if self.is_low_detail { 0.0 } else { 0.0045 * sin(angle * 19.0 + self.seed) + 0.003 * sin(angle * 31.0) }
    }

    fn random(self, salt: usize) -> f64 {
        hash_noise(self.seed + salt as f64)
    }
}

/// Причёска человека по стилю.
pub fn add_hair(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool, face: &Face) {
    let style = person.style.unwrap_or(match (person.is_female, person.has_long_hair) {
        (false, _) => HairStyle::Short,
        (true, true) => HairStyle::Long,
        (true, false) => HairStyle::Bob,
    });
    let locks = Locks { seed: face.seed * 40.0, is_low_detail };
    match style {
        HairStyle::Bald => add_bald_rim(mesh, is_low_detail, face),
        HairStyle::Short => add_cropped_hair(mesh, style, 0.013, locks, face),
        HairStyle::Side => add_cropped_hair(mesh, style, 0.021, locks, face),
        HairStyle::Top => add_cropped_hair(mesh, style, 0.03, locks, face),
        HairStyle::Bun => add_cropped_hair(mesh, style, 0.009, locks, face),
        HairStyle::Curly => add_cropped_hair(mesh, style, 0.028, locks, face),
        HairStyle::Crop => add_cropped_hair(mesh, style, 0.006, locks, face),
        HairStyle::Part => add_cropped_hair(mesh, style, 0.022, locks, face),
        HairStyle::Tail | HairStyle::Knot | HairStyle::Braid => add_tied_hair(mesh, style, locks, face),
        HairStyle::Long | HairStyle::Bob => {
            let sides = if is_low_detail { 10 } else { 30 };
            let hair = FallingHair { is_long: style == HairStyle::Long, sides, top: 1.823, thickness: 0.018 };
            add_falling_hair(mesh, person, is_low_detail, face, &hair);
        }
    }
}

/// Волосы вокруг лысины.
fn add_bald_rim(mesh: &mut PersonMesh, is_low_detail: bool, face: &Face) {
    let edge = |degrees, _| min(short_hairline(degrees), 1.75);
    let thickness = |degrees, t, _| if degrees < 66.0 { -0.006 } else { 0.007 * (1.0 - t * 0.75) * smooth_step(66.0, 84.0, degrees) };
    let shell = HairShell::new(if is_low_detail { 10 } else { 24 }, 3, &edge, &thickness);
    add_hair_shell(mesh, face, HAIR, &HairShell { top: 1.755, ..shell });
}

/// Короткие причёски: оболочка и пряди по стилю.
fn add_cropped_hair(mesh: &mut PersonMesh, style: HairStyle, volume: f64, locks: Locks, face: &Face) {
    let is_low_detail = locks.is_low_detail;
    let forehead_lift = 0.012 * if face.age > 0.45 { 1.0 } else { 0.3 };
    let edge = |degrees: f64, angle: f64| {
        short_hairline(degrees)
            + locks.jag(angle) * if !(70.0..=125.0).contains(&degrees) { 1.0 } else { 0.4 }
            + forehead_lift * bump(degrees - 38.0, 14.0)
    };
    let thickness = |degrees: f64, t: f64, angle: f64| {
        let top = 1.0 - smooth_step(0.38, 0.8, t);
        let front = 1.0 - smooth_step(30.0, 85.0, degrees);
        let mut thickness = lerp(if style == HairStyle::Crop { 0.0045 } else { 0.0085 }, volume, top)
            + (0.003 + 0.005 * top) * (locks.clump(angle, t) - 0.6) * if volume > 0.01 { 1.0 } else { 0.0 };
        match style {
            HairStyle::Top => thickness += 0.016 * front * top,
            HairStyle::Side => thickness += 0.008 * sin(angle + 0.8) * top,
            HairStyle::Part => thickness += 0.006 * front,
            HairStyle::Curly => {
                thickness += 0.01 * sin(angle * 6.0 + t * 9.0 + locks.seed) * sin(t * 13.0 + angle * 3.0) + 0.004;
            }
            _ => {}
        }
        if t > 0.99 { 0.0008 } else { thickness }
    };
    let shade = |_, t, angle| locks.shade(t, angle);
    let shell = HairShell::new(if is_low_detail { 10 } else { 30 }, if is_low_detail { 4 } else { 8 }, &edge, &thickness);
    add_hair_shell(mesh, face, HAIR, &HairShell { shade: if is_low_detail { None } else { Some(&shade) }, ..shell });
    if is_low_detail {
        return;
    }
    add_style_strands(mesh, style, locks, face);
    if style == HairStyle::Crop {
        return;
    }
    for side in [-1.0, 1.0] {
        for i in [0.0, 1.0] {
            let nodes = [
                [side * (76.0 + i * 7.0), 1.73, 0.008],
                [side * (77.0 + i * 6.0), 1.707, 0.007],
                [side * (76.0 + i * 5.0), 1.687 - 0.004 * i, 0.002],
            ];
            add_scalp_strand(mesh, face, &nodes, 0.006);
        }
    }
}

fn add_style_strands(mesh: &mut PersonMesh, style: HairStyle, locks: Locks, face: &Face) {
    let random = |salt: usize| locks.random(salt);
    match style {
        HairStyle::Short => {
            for i in 0..11 {
                let degrees = (i as f64 - 5.0) * 7.5 + random(i) * 4.0;
                let nodes = [
                    [degrees * 0.8, 1.803, 0.012],
                    [degrees * 0.95, 1.786, 0.013 + 0.004 * random(i + 9)],
                    [degrees + 3.0 * (random(i + 3) - 0.5), 1.768 - 0.004 * random(i), 0.009],
                ];
                add_scalp_strand(mesh, face, &nodes, 0.0085 + 0.003 * random(i + 5));
            }
        }
        HairStyle::Side => {
            for i in 0..9 {
                let index = i as f64;
                let degrees = -34.0 + index * 8.5;
                let nodes = [
                    [34.0 - index * 3.0, 1.803 - 0.001 * index, 0.018],
                    [degrees * 0.5 + 16.0, 1.795, 0.024],
                    [degrees, 1.782 - 0.004 * random(i), 0.021],
                    [degrees - 9.0, 1.765 - 0.007 * random(i + 2), 0.01],
                ];
                add_scalp_strand(mesh, face, &nodes, 0.011);
            }
        }
        HairStyle::Top => {
            for i in 0..9 {
                let degrees = (i as f64 - 4.0) * 8.5;
                let nodes = [
                    [degrees, 1.766, 0.004],
                    [degrees * 0.95, 1.776, 0.026 + 0.006 * random(i)],
                    [degrees * 0.7, 1.796, 0.036],
                    [degrees * 0.4, 1.812, 0.03],
                ];
                add_scalp_strand(mesh, face, &nodes, 0.01);
            }
        }
        HairStyle::Part => {
            for i in 0..12 {
                let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                let pair = (i / 2) as f64;
                let degrees = side * (8.0 + pair * 10.0);
                let nodes = [
                    [side * 3.0, 1.812 - 0.003 * pair, 0.018],
                    [degrees * 0.7, 1.796, 0.025],
                    [degrees * 1.05, 1.765 - 0.004 * pair, 0.021],
                    [degrees * 1.12 + side * 4.0, 1.722 - 0.006 * random(i), 0.01],
                ];
                add_scalp_strand(mesh, face, &nodes, 0.0125);
            }
        }
        HairStyle::Curly => {
            for i in 0..14 {
                let degrees = (i as f64 - 6.5) * 11.0;
                let center = lifted_point(face, 1.772 + 0.02 * random(i), degrees * PI / 180.0, 0.018);
                mesh.blob(center, [0.013, 0.012, 0.013], HAIR.shaded(0.8 + 0.2 * random(i)), HEAD_BONES, 5, 3);
            }
        }
        HairStyle::Bun => mesh.blob([0.0, 1.802, -0.09], [0.03, 0.027, 0.028], HAIR, HEAD_BONES, 9, 5),
        _ => {}
    }
}

/// Собранные сзади волосы: хвост, пучок, коса.
fn add_tied_hair(mesh: &mut PersonMesh, style: HairStyle, locks: Locks, face: &Face) {
    let is_low_detail = locks.is_low_detail;
    let hairline = edge_of(&[
        [0.0, 1.776],
        [30.0, 1.768],
        [52.0, 1.738],
        [66.0, 1.705],
        [78.0, 1.7],
        [92.0, 1.722],
        [108.0, 1.71],
        [125.0, 1.66],
        [180.0, 1.615],
    ]);
    let edge = |degrees, angle| hairline(degrees, angle) + locks.jag(angle) * 0.6;
    let thickness = |degrees, t, angle| {
        if t > 0.99 { 0.0008 } else { 0.011 + 0.0035 * locks.clump(angle, t) + 0.004 * smooth_step(100.0, 170.0, degrees) * (1.0 - t) }
    };
    let shade = |_, t, angle| locks.shade(t, angle);
    let shell = HairShell::new(if is_low_detail { 10 } else { 30 }, if is_low_detail { 4 } else { 8 }, &edge, &thickness);
    add_hair_shell(mesh, face, HAIR, &HairShell { shade: if is_low_detail { None } else { Some(&shade) }, ..shell });
    if !is_low_detail {
        for side in [-1.0, 1.0] {
            let path = [
                node(lifted_point(face, 1.765, side * 0.75, 0.006), 0.004, 0.004 * 0.5),
                node([side * 0.068, 1.72, 0.046], 0.004, 0.004 * 0.5),
                node([side * 0.07, 1.67, 0.043], 0.003, 0.003 * 0.5),
                node([side * 0.064, 1.628, 0.047], 0.0008, 0.0008 * 0.5),
            ];
            add_strand(mesh, &path, HairBones::Head);
        }
    }
    if style == HairStyle::Knot {
        add_knot(mesh, is_low_detail);
    } else {
        add_tail(mesh, style == HairStyle::Braid, is_low_detail);
    }
}

fn add_knot(mesh: &mut PersonMesh, is_low_detail: bool) {
    let (sides, stacks) = if is_low_detail { (5, 3) } else { (10, 6) };
    mesh.blob([0.0, 1.79, -0.103], [0.04, 0.036, 0.034], HAIR, HEAD_BONES, sides, stacks);
    if is_low_detail {
        return;
    }
    for i in 0..5 {
        let angle = f64::from(i) * 1.25;
        let path = [
            node([cos(angle) * 0.036, 1.79 + sin(angle) * 0.03, -0.115], 0.012, 0.008),
            node([cos(angle + 0.8) * 0.03, 1.79 + sin(angle + 0.8) * 0.026, -0.134], 0.012, 0.006),
            node([cos(angle + 1.9) * 0.012, 1.79 + sin(angle + 1.9) * 0.01, -0.139], 0.008, 0.003),
        ];
        add_strand(mesh, &path, HairBones::Head);
    }
}

fn add_tail(mesh: &mut PersonMesh, is_braid: bool, is_low_detail: bool) {
    const TAIL: [[f64; 3]; 7] = [
        [1.752, -0.115, 0.017],
        [1.74, -0.142, 0.026],
        [1.69, -0.158, 0.029],
        [1.62, -0.158, 0.027],
        [1.55, -0.156, 0.024],
        [1.48, -0.158, 0.018],
        [1.43, -0.158, 0.005],
    ];
    let band = if is_low_detail { HAIR } else { paint(Slot::Dark, Material::Tee) };
    mesh.blob([0.0, 1.752, -0.104], [0.016, 0.014, 0.014], band, HEAD_BONES, if is_low_detail { 4 } else { 7 }, 3);
    if is_braid && !is_low_detail {
        for i in 0..9 {
            let index = f64::from(i);
            mesh.blob(
                [if i % 2 == 1 { 0.009 } else { -0.009 }, 1.735 - index * 0.037, -0.146 - 0.003 * min(index, 4.0)],
                [0.019 - 0.0009 * index, 0.026, 0.017],
                HAIR,
                HairBones::Falling,
                6,
                4,
            );
        }
        return;
    }
    let rings: Vec<Ring> = TAIL
        .iter()
        .enumerate()
        .map(|(i, &[y, z, radius])| {
            let phase = i as f64;
            ring(if is_low_detail { 4 } else { 10 }, |angle| {
                let uneven =
                    if is_low_detail { 1.0 } else { 1.0 + 0.12 * sin(angle * 4.0 + phase * 0.7) + 0.05 * sin(angle * 3.0 - phase) };
                let radius = radius * uneven;
                [sin(angle) * radius * 1.1, y, z + cos(angle) * radius * 0.8, 0.8 + 0.2 * sin(angle * 4.0 + phase * 0.7)]
            })
        })
        .collect();
    mesh.skin(&rings, HAIR, HairBones::Falling, Ends::CapBoth);
}

/// Каре или длинные волосы.
pub struct FallingHair {
    pub is_long: bool,
    pub sides: usize,
    pub top: f64,
    pub thickness: f64,
}

/// Каре или длинные волосы с чёлкой и прядями.
pub fn add_falling_hair(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool, face: &Face, hair: &FallingHair) {
    let locks = Locks { seed: face.seed * 40.0, is_low_detail };
    let FallingHair { is_long, sides, top, thickness } = *hair;
    let is_under_hat = top < 1.8;
    let cloth = person.wear.thickness();
    let back_bottom = match (is_long, person.is_goth) {
        (false, _) => 1.562,
        (true, true) => 1.27,
        (true, false) => 1.355,
    };
    let side_bottom = if is_long { 1.478 } else { 1.568 };
    let hairline = edge_of(&[
        [0.0, 1.784],
        [12.0, 1.779],
        [30.0, 1.757],
        [44.0, 1.728],
        [56.0, 1.692],
        [66.0, if is_long { 1.6 } else { 1.63 }],
        [75.0, side_bottom + 0.02],
        [86.0, side_bottom],
        [104.0, side_bottom],
        [122.0, if is_long { 1.42 } else { 1.562 }],
        [140.0, back_bottom + 0.01],
        [180.0, back_bottom],
    ]);
    let edge = |degrees: f64, angle: f64| {
        let ragged = if is_low_detail {
            0.0
        } else {
            smooth_step(50.0, 75.0, degrees) * if is_long { 0.016 } else { 0.005 } * sin(angle * 9.0 + sides as f64)
                + if degrees < 50.0 { 0.002 * sin(angle * 21.0) } else { 0.0 }
        };
        min(hairline(degrees, angle), if is_under_hat { 1.765 } else { 9.0 }) + ragged
    };
    let thickness = |degrees: f64, t: f64, angle: f64| {
        (if is_under_hat && t < 0.45 { 0.002 } else { thickness })
            + if is_low_detail { 0.0 } else { 0.0045 * (locks.clump(angle, t) - 0.4) }
            + if is_long { 0.0 } else { 0.007 * smooth_step(0.5, 0.8, t) }
            - if degrees < 50.0 && t > 0.98 { 0.013 } else { 0.0 }
    };
    let shade = |_, t, angle| locks.shade(t, angle);
    let fall = |[x, point_y, z]: [f64; 3], y: f64, angle: f64, _: f64| {
        let (sine, cosine) = (sin(angle), cos(angle));
        let falling = smooth_step(1.665, 1.55, y);
        let on_shoulders = smooth_step(1.6, 1.47, y);
        let wave = 1.0 + if is_low_detail { 0.0 } else { 0.045 * sin(angle * 8.0 + y * 7.0) };
        let fallen_x = sine * lerp(0.09, 0.105, on_shoulders) * wave;
        let fallen_z = if cosine > 0.0 { cosine * 0.045 } else { cosine * lerp(0.09, 0.146 + cloth * 1.3, on_shoulders) * wave };
        let pinch = if is_long { 0.0 } else { smooth_step(1.6, 1.56, y) * 0.1 };
        [lerp(x, fallen_x, falling) * (1.0 - pinch), point_y, lerp(z, fallen_z + 0.002, falling) * (1.0 - pinch)]
    };
    let shell = HairShell {
        top,
        bones: if is_long { HairBones::Falling } else { HairBones::Head },
        shade: if is_low_detail { None } else { Some(&shade) },
        fall: Some(&fall),
        ..HairShell::new(sides, if is_low_detail { 5 } else { 12 }, &edge, &thickness)
    };
    add_hair_shell(mesh, face, HAIR, &shell);
    if is_low_detail {
        return;
    }
    if person.has_bangs {
        add_bangs(mesh, locks, face);
    } else {
        add_face_strands(mesh, is_long, is_under_hat, face);
    }
    if is_long {
        add_chest_strands(mesh, cloth);
    }
}

fn add_bangs(mesh: &mut PersonMesh, locks: Locks, face: &Face) {
    for i in 0..11 {
        let degrees = (i as f64 - 5.0) * 8.5;
        let nodes = [
            [degrees * 0.35, 1.812, 0.018],
            [degrees * 0.8, 1.785, 0.022],
            [degrees + 2.0 * (locks.random(i) - 0.5), 1.752, 0.013],
            [degrees + 5.0 * (locks.random(i) - 0.5), 1.727 - 0.006 * locks.random(i + 4), 0.005],
        ];
        add_scalp_strand(mesh, face, &nodes, 0.0145);
    }
}

fn add_face_strands(mesh: &mut PersonMesh, is_long: bool, is_under_hat: bool, face: &Face) {
    for side in [-1.0, 1.0] {
        for i in 0..if is_under_hat { 2 } else { 4 } {
            let i = f64::from(i);
            let (root, next) = if is_under_hat {
                (lifted_point(face, 1.728, side * (0.55 + 0.1 * i), 0.002), lifted_point(face, 1.715, side * (0.62 + 0.12 * i), 0.005))
            } else {
                (
                    lifted_point(face, 1.812 - 0.004 * i, side * (0.1 + 0.13 * i), 0.017),
                    lifted_point(face, 1.755 - 0.004 * i, side * (0.62 + 0.12 * i), 0.017),
                )
            };
            let path = [
                node(root, 0.01, 0.004),
                node(next, 0.011, 0.005),
                node([side * (0.076 + 0.002 * i), 1.7, 0.04 - 0.01 * i], 0.011, 0.005),
                node([side * (0.078 + 0.002 * i), 1.63, 0.036 - 0.01 * i], 0.01, 0.004),
                node([side * (0.07 + 0.004 * i), if is_long { 1.545 } else { 1.572 }, 0.038 - 0.01 * i], 0.002, 0.002 * 0.5),
            ];
            add_strand(mesh, &path, HairBones::Head);
        }
    }
}

fn add_chest_strands(mesh: &mut PersonMesh, cloth: f64) {
    for side in [-1.0, 1.0] {
        for i in [0.0, 1.0] {
            let path = [
                node([side * (0.078 - 0.008 * i), 1.62, 0.028], 0.014, 0.007),
                node([side * (0.082 - 0.006 * i), 1.55, 0.04], 0.017, 0.008),
                node([side * (0.092 - 0.006 * i), 1.492, 0.066 + cloth * 0.6], 0.018, 0.008),
                node([side * (0.094 - 0.016 * i), 1.44, 0.104 + cloth], 0.017, 0.007),
                node([side * (0.09 - 0.016 * i), 1.38, 0.124 + cloth], 0.013, 0.005),
                node([side * (0.082 - 0.012 * i), 1.335 - 0.02 * i, 0.132 + cloth], 0.002, 0.001),
            ];
            add_strand(mesh, &path, HairBones::Falling);
        }
    }
}
