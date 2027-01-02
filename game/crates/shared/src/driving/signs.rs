//! Дорожные знаки: какие бывают, как выглядит стрелка и как построить столб с табличкой.

use crate::geometry::PropMesh;
use crate::js::{cos, hypot, sign, sin};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum RoadSignFace {
    NoEntry,
    OneWay,
    Yield,
    Stop,
    Speed20,
    Speed40,
    Speed50,
    Speed60,
    Speed70,
    NoLeftTurn,
    NoRightTurn,
    NoUTurn,
    OnlyLeftTurn,
    OnlyRightTurn,
    OnlyStraightOn,
}

impl RoadSignFace {
    pub const ALL: [Self; 15] = [
        Self::NoEntry,
        Self::OneWay,
        Self::Yield,
        Self::Stop,
        Self::Speed20,
        Self::Speed40,
        Self::Speed50,
        Self::Speed60,
        Self::Speed70,
        Self::NoLeftTurn,
        Self::NoRightTurn,
        Self::NoUTurn,
        Self::OnlyLeftTurn,
        Self::OnlyRightTurn,
        Self::OnlyStraightOn,
    ];

    /// Имя модели, с ним же знак стоит в данных города после `road_`.
    pub fn name(self) -> &'static str {
        match self {
            Self::NoEntry => "road_noEntry",
            Self::OneWay => "road_oneWay",
            Self::Yield => "road_yield",
            Self::Stop => "road_stop",
            Self::Speed20 => "road_speed20",
            Self::Speed40 => "road_speed40",
            Self::Speed50 => "road_speed50",
            Self::Speed60 => "road_speed60",
            Self::Speed70 => "road_speed70",
            Self::NoLeftTurn => "road_no_left_turn",
            Self::NoRightTurn => "road_no_right_turn",
            Self::NoUTurn => "road_no_u_turn",
            Self::OnlyLeftTurn => "road_only_left_turn",
            Self::OnlyRightTurn => "road_only_right_turn",
            Self::OnlyStraightOn => "road_only_straight_on",
        }
    }

    /// Знак по имени из данных города, без `road_`.
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|face| face.name().strip_prefix("road_") == Some(key))
    }

    fn arrow(self) -> Option<&'static str> {
        match self {
            Self::OneWay | Self::OnlyStraightOn => Some("through"),
            Self::NoLeftTurn | Self::OnlyLeftTurn => Some("left"),
            Self::NoRightTurn | Self::OnlyRightTurn => Some("right"),
            Self::NoUTurn => Some("reverse"),
            _ => None,
        }
    }

    fn speed(self) -> Option<[usize; 2]> {
        match self {
            Self::Speed20 => Some([2, 0]),
            Self::Speed40 => Some([4, 0]),
            Self::Speed50 => Some([5, 0]),
            Self::Speed60 => Some([6, 0]),
            Self::Speed70 => Some([7, 0]),
            _ => None,
        }
    }

    fn is_mandatory(self) -> bool {
        matches!(self, Self::OneWay | Self::OnlyLeftTurn | Self::OnlyRightTurn | Self::OnlyStraightOn)
    }
}

/// Штрих с наконечником или без, выпуклыми кусками.
fn stroke(shapes: &mut Vec<Vec<[f64; 2]>>, [x, y]: [f64; 2], [mut a, mut b]: [f64; 2], has_head: bool) {
    let length = hypot(&[a - x, b - y]);
    let (u, v) = ((a - x) / length, (b - y) / length);
    if has_head {
        shapes.push(vec![[a - 0.51 * u + 0.34 * v, b - 0.51 * v - 0.34 * u], [a, b], [a - 0.51 * u - 0.34 * v, b - 0.51 * v + 0.34 * u]]);
        a -= 0.5 * u;
        b -= 0.5 * v;
    }
    shapes.push(vec![
        [x + 0.115 * v, y - 0.115 * u],
        [a + 0.115 * v, b - 0.115 * u],
        [a - 0.115 * v, b + 0.115 * u],
        [x - 0.115 * v, y + 0.115 * u],
    ]);
}

/// Стрелка из выпуклых кусков: вправо и вперёд. Имя как в OpenStreetMap, у незнакомого кусков нет. Одни и те же для асфальта и знаков.
pub fn road_arrow(token: &str) -> Vec<Vec<[f64; 2]>> {
    let mut shapes = vec![];
    let side = if token.ends_with("left") { -1.0 } else { 1.0 };
    let strokes: &[([f64; 2], [f64; 2], bool)] = match token {
        "through" => &[([0.0, -1.0], [0.0, 1.0], true)],
        "left" | "right" => &[([0.0, -1.0], [0.0, 0.48], false), ([-0.115 * side, 0.365], [side, 0.365], true)],
        "slight_left" | "slight_right" => &[([0.0, -1.0], [0.0, 0.04], false), ([-0.04 * side, -0.04], [0.87 * side, 0.9], true)],
        "merge_to_left" | "merge_to_right" => &[
            ([-0.48 * side, -1.0], [-0.48 * side, -0.38], false),
            ([-0.52 * side, -0.42], [0.48 * side, 0.32], false),
            ([0.44 * side, 0.26], [0.44 * side, 1.0], true),
        ],
        "psv" => &[([-0.66, -0.92], [-0.06, 0.92], false), ([0.66, -0.92], [0.06, 0.92], false), ([-0.46, -0.28], [0.46, -0.28], false)],
        "sharp_left" | "sharp_right" => &[([0.0, -1.0], [0.0, 0.62], false), ([-0.04 * side, 0.54], [0.91 * side, -0.2], true)],
        "reverse" => &[
            ([0.35, -1.0], [0.35, 0.39], false),
            ([0.415, 0.275], [0.07, 0.675], false),
            ([0.13, 0.63], [-0.38, 0.63], false),
            ([-0.32, 0.675], [-0.665, 0.275], false),
            ([-0.6, 0.39], [-0.6, -0.7], true),
        ],
        _ => &[],
    };
    for &(from, to, has_head) in strokes {
        stroke(&mut shapes, from, to, has_head);
    }
    shapes
}

const METAL: [f64; 4] = [0.31, 0.33, 0.34, 0.0];
const WHITE: [f64; 4] = [0.95, 0.95, 0.92, 0.0];
const RED: [f64; 4] = [0.88, 0.012, 0.012, 0.0];
const BLUE: [f64; 4] = [0.008, 0.095, 0.55, 0.0];
const BLACK: [f64; 4] = [0.009, 0.01, 0.012, 0.0];

const SQUARE: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
const TRIANGLE: [[f64; 2]; 3] = [[-1.0, 0.64], [0.0, -1.09], [1.0, 0.64]];
const SIGN_HEIGHT: f64 = 2.54;

/// Цифры из сегментов, как на табло.
const DIGITS: [&str; 10] = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg"];

/// Середина и полуразмеры сегмента.
fn letter_segment(letter: char) -> [f64; 4] {
    match letter {
        'a' => [0.0, 1.0, 0.6, 0.095],
        'b' => [0.51, 0.5, 0.095, 0.55],
        'c' => [0.51, -0.5, 0.095, 0.55],
        'd' => [0.0, -1.0, 0.6, 0.095],
        'e' => [-0.51, -0.5, 0.095, 0.55],
        'f' => [-0.51, 0.5, 0.095, 0.55],
        'g' => [0.0, 0.0, 0.6, 0.095],
        _ => [0.0, 0.0, 0.095, 1.0],
    }
}

/// Плоская фигура на табличке. Отрицательная глубина: смотрит назад.
fn add_face(mesh: &mut PropMesh, points: &[[f64; 2]], color: [f64; 4], depth: f64, [width, height]: [f64; 2]) {
    let side = sign(depth);
    let corner = |&[x, y]: &[f64; 2]| mesh.add_vertex([x * width, SIGN_HEIGHT + y * height, depth], [0.0, 0.0, side], color);
    let mut indices: Vec<u32> = points.iter().map(corner).collect();
    if side < 0.0 {
        indices.reverse();
    }
    mesh.add_fan(&indices);
}

/// Строит знак на столбе в метрах, лицом к +Z. Сзади голый металл, чтобы встречные не увидели чужой запрет.
pub fn draw_road_sign(mesh: &mut PropMesh, face: RoadSignFace) {
    use std::f64::consts::PI;
    let circle = || (0..32).map(|i| f64::from(i) * PI / 16.0).map(|angle| [cos(angle), sin(angle)]).collect();
    let octagon = || (0..8).map(|i| (f64::from(i) + 0.5) * PI / 4.0).map(|angle| [cos(angle), sin(angle)]).collect();
    let shape: Vec<[f64; 2]> = match face {
        RoadSignFace::Yield => TRIANGLE.to_vec(),
        RoadSignFace::Stop => octagon(),
        RoadSignFace::OneWay => SQUARE.to_vec(),
        _ => circle(),
    };
    let is_mandatory = face.is_mandatory();

    mesh.cylinder([0.0, 0.0, -0.07], &[[0.047, 0.0], [0.041, SIGN_HEIGHT + 0.18]], METAL, 7, [1.0, 1.0]);
    add_face(mesh, &shape, METAL, -0.022, [0.43; 2]);
    for (i, &a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        let normal = [b[1] - a[1], a[0] - b[0], 0.0];
        let rim = [(a, -0.022), (b, -0.022), (b, 0.022), (a, 0.022)];
        let corners = rim.map(|([x, y], z)| mesh.add_vertex([x * 0.43, SIGN_HEIGHT + y * 0.43, z], normal, METAL));
        mesh.add_quad(corners);
    }
    add_face(mesh, &shape, WHITE, 0.022, [0.43; 2]);
    add_face(mesh, &shape, if is_mandatory { BLUE } else { RED }, 0.027, [0.401; 2]);
    if face == RoadSignFace::Yield {
        add_face(mesh, &shape, WHITE, 0.033, [0.29; 2]);
        return;
    }
    let speed = face.speed();
    if face == RoadSignFace::Stop || speed.is_some() {
        let (letters, size, color) = match speed {
            Some(digits) => {
                add_face(mesh, &shape, WHITE, 0.033, [0.327; 2]);
                (digits.map(|digit| DIGITS[digit]).to_vec(), 0.16, BLACK)
            }
            None => (vec![DIGITS[5], "at", DIGITS[0], "abefg"], 0.095, WHITE),
        };
        for (i, segments) in letters.iter().enumerate() {
            let x = (i as f64 - (letters.len() - 1) as f64 / 2.0) * 1.48;
            for [u, v, width, height] in segments.chars().map(letter_segment) {
                add_face(mesh, &SQUARE.map(|[a, b]| [x + u + a * width, v + b * height]), color, 0.039, [size; 2]);
            }
        }
        return;
    }
    if face == RoadSignFace::NoEntry {
        add_face(mesh, &SQUARE, WHITE, 0.034, [0.292, 0.077]);
        return;
    }
    if !is_mandatory {
        add_face(mesh, &shape, WHITE, 0.033, [0.327; 2]);
    }
    let size = if face == RoadSignFace::OneWay { 0.317 } else { 0.23 };
    let arrow = face.arrow().unwrap_or_default();
    for points in road_arrow(arrow) {
        add_face(mesh, &points, if is_mandatory { WHITE } else { BLACK }, 0.039, [size; 2]);
    }
    if !is_mandatory {
        let mut bar = [[-0.27, 0.2], [0.2, -0.27], [0.27, -0.2], [-0.2, 0.27]];
        let mirror = if arrow == "right" { -1.0 } else { 1.0 };
        if mirror < 0.0 {
            bar.reverse();
        }
        add_face(mesh, &bar, RED, 0.046, [mirror, 1.0]);
    }
}
