use std::sync::LazyLock;

use shared::js::{cos, max, pow, sign, sin};
use shared::math::{clamp01, lerp};

use super::outfit::BodyOptions;
use crate::people::mesh_builder::{Bones, SkinPoint, Spline, at, bump, smooth_step};

type Profile = LazyLock<Spline<4, 3>>;

static MALE: Profile = LazyLock::new(|| {
    Spline::new(&[
        [0.8, 0.152, 0.098, 0.114],
        [0.86, 0.167, 0.107, 0.128],
        [0.93, 0.17, 0.111, 0.124],
        [1.0, 0.161, 0.111, 0.108],
        [1.08, 0.15, 0.111, 0.097],
        [1.16, 0.152, 0.112, 0.099],
        [1.24, 0.162, 0.118, 0.108],
        [1.32, 0.169, 0.125, 0.117],
        [1.38, 0.173, 0.12, 0.12],
        [1.43, 0.168, 0.103, 0.115],
        [1.465, 0.148, 0.083, 0.105],
        [1.49, 0.115, 0.067, 0.093],
        [1.515, 0.082, 0.056, 0.079],
        [1.54, 0.065, 0.052, 0.068],
        [1.57, 0.0595, 0.051, 0.062],
        [1.61, 0.057, 0.04, 0.056],
    ])
});

static FEMALE: Profile = LazyLock::new(|| {
    Spline::new(&[
        [0.8, 0.16, 0.098, 0.124],
        [0.86, 0.175, 0.106, 0.139],
        [0.93, 0.176, 0.108, 0.134],
        [1.0, 0.156, 0.106, 0.11],
        [1.08, 0.133, 0.1, 0.089],
        [1.14, 0.129, 0.098, 0.086],
        [1.22, 0.14, 0.108, 0.096],
        [1.3, 0.152, 0.118, 0.105],
        [1.36, 0.157, 0.112, 0.109],
        [1.41, 0.155, 0.096, 0.107],
        [1.445, 0.144, 0.079, 0.1],
        [1.475, 0.117, 0.063, 0.09],
        [1.5, 0.079, 0.05, 0.075],
        [1.525, 0.056, 0.044, 0.063],
        [1.56, 0.05, 0.043, 0.055],
        [1.61, 0.049, 0.036, 0.05],
    ])
});

static CHILD: Profile = LazyLock::new(|| {
    Spline::new(&[
        [0.8, 0.15, 0.108, 0.118],
        [0.86, 0.158, 0.118, 0.127],
        [0.93, 0.158, 0.124, 0.121],
        [1.0, 0.153, 0.127, 0.108],
        [1.08, 0.149, 0.127, 0.101],
        [1.18, 0.148, 0.122, 0.102],
        [1.28, 0.151, 0.116, 0.106],
        [1.36, 0.15, 0.105, 0.107],
        [1.42, 0.145, 0.092, 0.104],
        [1.465, 0.126, 0.077, 0.096],
        [1.5, 0.09, 0.061, 0.083],
        [1.535, 0.059, 0.048, 0.064],
        [1.57, 0.051, 0.044, 0.054],
        [1.61, 0.05, 0.038, 0.05],
    ])
});

pub const COLLAR_BONES: Bones = [1.0, 1.0, 0.0];
pub const SQUARENESS: f64 = 2.0 / 2.25;

pub fn torso_bones(point: &SkinPoint) -> Bones {
    if point[1] > 0.97 {
        [0.0, 1.0, clamp01((point[1] - 0.97) / 0.13)]
    } else {
        let thigh = if point[0] > 0.0 { 7.0 } else { 9.0 };
        [0.0, thigh, 0.62 * smooth_step(0.93, 0.45, point[1]) * smooth_step(0.0, 0.07, point[0].abs())]
    }
}

/// Полуширина, перед и спина туловища на высоте.
pub fn torso_section(person: &BodyOptions, y: f64, drape: f64) -> [f64; 3] {
    let profile = if person.is_kid {
        &CHILD
    } else if person.is_female {
        &FEMALE
    } else {
        &MALE
    };
    let fat = person.fat;
    let y = max(y, 0.8);
    let [mut half_width, mut front, mut back] = profile.at(y);
    if fat != 0.0 {
        let belly = bump(y - 1.04, 0.2) * fat;
        half_width *= 1.0 + 0.3 * belly + 0.07 * fat;
        front *= 1.0 + 0.85 * belly + 0.06 * fat;
        back *= 1.0 + 0.22 * belly + 0.1 * fat;
        if y > 1.44 {
            half_width += 0.01 * fat;
            front += 0.008 * fat;
        }
    }
    if person.is_old {
        back += 0.022 * bump(y - 1.42, 0.1);
        front += 0.018 * bump(y - 1.03, 0.1) - 0.01 * bump(y - 1.38, 0.09);
    }
    if drape != 0.0 && y < 1.32 {
        let [chest_width, chest_front, chest_back] = profile.at(1.32);
        let sash = if person.has_sash { bump(y - 1.06, 0.09) } else { 0.0 };
        let hang = drape * smooth_step(1.32, 1.18, y) * if person.is_female { 0.72 } else { 1.0 } * (1.0 - 0.75 * sash);
        let fat_scale = 1.0 + 0.07 * fat;
        let bust = if person.is_female { 0.01 } else { 0.0 };
        half_width = max(half_width, lerp(half_width, chest_width * fat_scale, hang));
        front = max(front, lerp(front, chest_front * fat_scale + bust, hang * 0.9));
        back = max(back, lerp(back, chest_back * fat_scale, hang * 0.75));
    }
    [half_width, front, back]
}

/// Полуширина, полуглубина и сдвиг середины.
pub fn torso_ellipse(person: &BodyOptions, y: f64) -> [f64; 3] {
    let [half_width, front, back] = torso_section(person, y, person.wear.drape());
    [half_width, (front + back) / 2.0, (front - back) / 2.0]
}

/// Точка поверхности туловища с грудью и складками спины.
pub fn torso_point(person: &BodyOptions, y: f64, angle: f64, offset: f64, drape: f64) -> SkinPoint {
    let [half_width, front, back] = torso_section(person, y, drape);
    let (sin, cos) = (sin(angle), cos(angle));
    let x = sign(sin) * pow(sin.abs(), SQUARENESS) * (half_width + offset);
    let wide = x.abs();
    let relief = 1.0 - 0.45 * drape;
    let mut z = if cos > 0.0 { pow(cos, SQUARENESS) * (front + offset) } else { -pow(-cos, SQUARENESS) * (back + offset) };
    if cos > 0.0 {
        let chest = if person.is_female {
            0.026 * bump(y - 1.292, 0.052) * bump(wide - 0.07, 0.05) - 0.005 * bump(y - 1.3, 0.05) * bump(wide, 0.022)
        } else if person.is_kid {
            0.0
        } else {
            0.0075 * bump(y - 1.345, 0.05) * bump(wide - 0.075, 0.05) - 0.005 * bump(wide, 0.014) * bump(y - 1.33, 0.09)
        };
        z += cos * relief * chest;
        if !person.is_kid {
            z += 0.0042
                * bump(y - 1.462 + -(0.1 * max(0.0, wide - 0.03)), 0.008)
                * smooth_step(0.018, 0.035, wide)
                * smooth_step(0.15, 0.1, wide)
                - 0.007 * bump(wide, 0.017) * bump(y - 1.47, 0.014);
        }
        if !person.is_female && !person.is_kid {
            z += 0.003 * bump(wide, 0.012) * bump(y - 1.545, 0.012);
        }
    } else {
        z -= -cos
            * relief
            * (-0.007 * bump(wide, 0.022) * smooth_step(0.95, 1.05, y) * smooth_step(1.5, 1.4, y)
                + 0.006 * bump(wide - 0.085, 0.045) * bump(y - 1.36, 0.07)
                + 0.01 * bump(wide - 0.075, 0.045) * bump(y - 0.875, 0.05));
    }
    at(x, y, z)
}
