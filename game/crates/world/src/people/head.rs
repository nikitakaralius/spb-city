mod beard;
mod hair;

use std::f64::consts::PI;
use std::sync::LazyLock;

pub use beard::{add_beard, add_mustache};
pub use hair::{FallingHair, HairBones, HairShell, add_falling_hair, add_hair, add_hair_shell, edge_of, short_hairline, style_under_hat};
use shared::js::{cos, pow, sign, sin};
use shared::math::lerp;

use super::body::outfit::BodyOptions;
use super::mesh_builder::{Bones, SkinPoint, Spline, at, bump, smooth_step};

pub const HEAD_BONES: Bones = [2.0, 2.0, 0.0];

/// Шум от 0 до 1 из зерна.
pub fn hash_noise(seed: f64) -> f64 {
    let hashed = sin(seed * 127.1 + 31.7) * 43758.5453;
    hashed - hashed.floor()
}

static HEAD: LazyLock<Spline<4, 3>> = LazyLock::new(|| {
    Spline::new(&[
        [1.556, 0.03, 0.052, 0.034],
        [1.568, 0.041, 0.0735, 0.042],
        [1.579, 0.0485, 0.0815, 0.047],
        [1.592, 0.0545, 0.084, 0.052],
        [1.608, 0.059, 0.082, 0.058],
        [1.622, 0.0618, 0.0845, 0.064],
        [1.645, 0.066, 0.0862, 0.076],
        [1.67, 0.0702, 0.0868, 0.086],
        [1.7, 0.0738, 0.088, 0.094],
        [1.717, 0.0752, 0.0915, 0.0965],
        [1.735, 0.0758, 0.0928, 0.0975],
        [1.757, 0.0742, 0.089, 0.0945],
        [1.778, 0.0675, 0.0785, 0.085],
        [1.797, 0.055, 0.0605, 0.068],
        [1.812, 0.0365, 0.0375, 0.045],
        [1.822, 0.015, 0.015, 0.019],
    ])
});

static NOSE: LazyLock<Spline<2, 1>> = LazyLock::new(|| {
    Spline::new(&[
        [1.645, 0.0],
        [1.65, 0.0095],
        [1.6555, 0.0178],
        [1.662, 0.0208],
        [1.669, 0.0178],
        [1.68, 0.0125],
        [1.694, 0.0078],
        [1.708, 0.004],
        [1.72, 0.0],
    ])
});

/// Черты лица: ширина, челюсть, подбородок, выступ, ширина и горбинка носа, скулы, брови, губы, полнота, возраст.
type Preset = [f64; 11];

const MALE: [Preset; 6] = [
    [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.35, 0.1],
    [0.965, 1.06, 1.15, 1.12, 1.0, 0.7, 0.7, 1.3, 0.8, 0.0, 0.35],
    [1.045, 1.1, 0.9, 0.92, 1.25, 0.0, 1.2, 1.1, 1.05, 0.8, 0.25],
    [0.975, 0.95, 0.95, 1.05, 0.9, 0.35, 1.35, 0.8, 0.9, 0.05, 0.2],
    [1.02, 1.0, 1.2, 1.15, 1.15, 0.9, 0.8, 1.5, 0.85, 0.3, 0.5],
    [1.0, 0.92, 0.85, 0.95, 1.05, 0.0, 0.9, 0.6, 1.15, 0.55, 0.0],
];
const FEMALE: [Preset; 5] = [
    [1.01, 0.9, 0.4, 0.7, 0.74, 0.0, 1.0, 0.0, 1.2, 0.6, 0.0],
    [0.975, 0.88, 0.6, 0.78, 0.72, 0.2, 1.3, 0.0, 1.1, 0.35, 0.1],
    [1.04, 0.92, 0.3, 0.68, 0.82, 0.0, 0.9, 0.0, 1.3, 0.9, 0.05],
    [0.99, 0.94, 0.6, 0.86, 0.8, 0.4, 1.2, 0.1, 1.0, 0.3, 0.3],
    [1.02, 0.88, 0.35, 0.63, 0.75, -0.4, 1.1, 0.0, 1.35, 0.7, 0.0],
];
const CHILD: [Preset; 1] = [[1.07, 0.93, -0.1, 0.42, 0.75, -0.9, 0.4, 0.0, 1.2, 1.7, 0.0]];

/// Лицо: черты и зерно, из которого они выбраны.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub seed: f64,
    pub width: f64,
    pub jaw_width: f64,
    pub chin: f64,
    pub nose_protrusion: f64,
    pub nose_width: f64,
    pub nose_hump: f64,
    pub cheekbones: f64,
    pub brow_ridge: f64,
    pub lips: f64,
    pub fullness: f64,
    pub age: f64,
}

impl Face {
    /// Черты из заготовки с разбросом.
    pub fn of(person: &BodyOptions) -> Self {
        let presets: &[Preset] = if person.is_kid {
            &CHILD
        } else if person.is_female {
            &FEMALE
        } else {
            &MALE
        };
        let seed = person.face_seed;
        let random_preset = || (hash_noise(seed * 91.0) * presets.len() as f64).floor() as usize;
        let preset = presets[person.face_preset.map_or_else(random_preset, |index| index % presets.len())];
        let [width, jaw_width, chin, nose_protrusion, nose_width, nose_hump, cheekbones, brow_ridge, lips, fullness, age]: Preset =
            std::array::from_fn(|i| preset[i] + if i < 2 { 0.02 } else { 0.12 } * (hash_noise(seed * 37.0 + i as f64) - 0.5));
        Self {
            seed,
            width: width * (1.0 + 0.035 * person.fat),
            jaw_width,
            chin,
            nose_protrusion,
            nose_width,
            nose_hump,
            cheekbones,
            brow_ridge,
            lips,
            fullness: fullness + 0.7 * person.fat,
            age: if person.is_old { 1.0 } else { age },
        }
    }
}

pub const RING_HEIGHTS: [f64; 26] = [
    1.557, 1.568, 1.579, 1.591, 1.601, 1.6105, 1.6185, 1.6255, 1.632, 1.64, 1.6475, 1.653, 1.659, 1.666, 1.675, 1.686, 1.6935, 1.7, 1.707,
    1.7155, 1.725, 1.74, 1.76, 1.783, 1.803, 1.816,
];
pub const COARSE_RING_HEIGHTS: [f64; 8] = [1.56, 1.59, 1.625, 1.66, 1.7, 1.74, 1.78, 1.81];

/// Угол вокруг головы: на лице точек больше, чем на затылке.
pub fn head_angle(index: usize, count: usize) -> f64 {
    let angle = index as f64 / count as f64 * 2.0 * PI;
    angle - 0.66 * sin(angle)
}

/// Точка гладкого черепа, без носа, глаз и губ.
pub fn skull_point(y: f64, angle: f64, face: &Face) -> SkinPoint {
    head_point(y, angle, face, false)
}

/// Точка головы с чертами лица.
pub fn surface_point(y: f64, angle: f64, face: &Face) -> SkinPoint {
    head_point(y, angle, face, true)
}

fn head_point(y: f64, angle: f64, face: &Face, has_features: bool) -> SkinPoint {
    let (sine, cosine) = (sin(angle), cos(angle));
    let jaw = smooth_step(1.665, 1.59, y);
    let [half_width, front, back] = HEAD.at(y);
    let x = sign(sine)
        * pow(sine.abs(), 0.92)
        * half_width
        * face.width
        * lerp(1.0, face.jaw_width, jaw)
        * (1.0 + face.fullness * 0.07 * bump(y - 1.622, 0.03));
    let mut z = if cosine > 0.0 { front * pow(cosine, 0.78) } else { -back * pow(-cosine, 0.92) };
    if cosine > 0.2 && has_features && y < 1.75 {
        z += features(x.abs(), y, face);
    }
    at(x, y + 0.036 * smooth_step(1.62, 1.56, y) * (1.0 - cosine) / 2.0, z + 0.004)
}

/// Насколько черты лица выступают над черепом.
fn features(x: f64, y: f64, face: &Face) -> f64 {
    0.0038 * face.cheekbones * bump(y - 1.673, 0.013) * bump(x - 0.05, 0.014)
        - 0.0038 * (1.0 - face.fullness) * bump(y - 1.634, 0.017) * bump(x - 0.051, 0.013)
        + 0.0028 * face.brow_ridge * bump(y - 1.7165, 0.0065) * bump(x - 0.027, 0.02)
        + 0.005 * face.chin * bump(x, 0.017) * bump(y - 1.592, 0.0115)
        - 0.0024 * bump(x, 0.03) * bump(y - 1.6085, 0.0055)
        - 0.0088 * bump(x - 0.03, 0.0145) * bump(y - 1.7005, 0.0095)
        - 0.0032 * bump(x - 0.0155, 0.007) * bump(y - 1.703, 0.01)
        + 0.0046 * bump(x - 0.0315, 0.0105) * bump(y - 1.6985, 0.0078)
        + face.lips * 0.0036 * bump(x, 0.0185) * (bump(y - 1.6318, 0.0042) * 0.85 + bump(y - 1.6188, 0.005))
        - 0.0022 * bump(y - 1.6257, 0.0022) * bump(x, 0.022)
        + face.nose_protrusion * NOSE.at(y)[0] * bump(x, if y < 1.668 { 0.0098 } else { 0.0074 })
        + 0.0085 * face.nose_width * bump(x - 0.0125, 0.0052) * bump(y - 1.6555, 0.0065)
        + face.nose_hump * 0.0032 * bump(y - 1.687, 0.011) * bump(x, 0.0085)
}

/// Затенение глазниц, крыльев носа и подбородка.
pub fn occlusion(&[x, y, z, _]: &SkinPoint) -> f64 {
    let x = x.abs();
    let front = if z > 0.04 { 1.0 } else { 0.0 };
    (0.58 + 0.42 * smooth_step(1.563, 1.592, y))
        * (1.0
            - front
                * (0.3 * bump(x - 0.021, 0.014) * bump(y - 1.7055, 0.009)
                    + 0.16 * bump(x - 0.0175, 0.006) * bump(y - 1.661, 0.012)
                    + 0.18 * bump(x, 0.02) * bump(y - 1.609, 0.006)
                    + 0.2 * bump(x, 0.013) * bump(y - 1.6455, 0.005)))
}
