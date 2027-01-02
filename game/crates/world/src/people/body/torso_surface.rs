use std::f64::consts::PI;

use shared::js::{asin, atan2, cos, max, min, pow, sign, sin};
use shared::math::{clamp, lerp};

use super::cloth::Wear;
use super::outfit::{CoatLength, Outfit};
use super::torso_shape::{SQUARENESS, torso_point, torso_section};
use crate::people::mesh_builder::{Ring, SkinPoint, bump, ring, smooth_step};

/// Стёжка пуховика.
pub fn quilt_offset(y: f64) -> f64 {
    0.0105 * (pow(sin(y * PI / 0.085).abs(), 0.6) - 0.75)
}

/// Поверхность одежды на туловище: складки, расклешение подола, точки для деталей.
impl Outfit<'_> {
    fn drape(&self) -> f64 {
        self.person.wear.drape()
    }

    pub fn torso_ring(&self, y: f64, offset: f64, drape: f64) -> Ring {
        ring(self.sides, |angle| torso_point(self.person, y, angle, offset, drape))
    }

    pub fn collar_height(&self, angle: f64) -> f64 {
        let is_female = self.person.is_female;
        let dip = match (self.has_round_neck, is_female) {
            (false, _) => 0.0,
            (true, true) => 0.05,
            (true, false) => 0.044,
        };
        let neck = if self.person.is_kid {
            1.528
        } else if self.has_round_neck {
            if is_female { 1.508 } else { 1.519 }
        } else {
            1.512
        };
        neck - if is_female { 0.01 } else { 0.0 } - dip * pow((1.0 + cos(angle)) / 2.0, 2.2)
    }

    fn fold_depth(&self, y: f64, angle: f64) -> f64 {
        let wrinkliness = self.person.wear.wrinkliness();
        if wrinkliness == 0.0 {
            return 0.0;
        }
        let seed = self.seed;
        let mut fold = 0.0055 * smooth_step(1.25, 0.93, y) * (sin(angle * 4.0 + seed + y * 5.0) + 0.7 * sin(angle * 6.0 - seed - y * 8.0));
        let turned = atan2(sin(angle), cos(angle)).abs();
        let from_side = (1.25 - if turned > 1.57 { PI - turned } else { turned }) * 0.17;
        let below_armpit = 1.37 - y;
        if below_armpit > 0.0 && below_armpit < 0.45 {
            let distance = (from_side * from_side + below_armpit * below_armpit).sqrt();
            fold += 0.005
                * sin(atan2(from_side, below_armpit) * 9.0 + seed)
                * smooth_step(0.03, 0.1, distance)
                * smooth_step(0.44, 0.16, distance);
        }
        if self.has_rib_hem {
            fold += 0.0055 * bump(y - self.rib_top - 0.045, 0.045) * (1.0 + 0.8 * sin(angle * 6.0 + seed + y * 45.0));
        }
        if self.person.has_sash {
            fold += 0.006 * bump(y - 1.0, 0.05) * sin(angle * 7.0 + seed);
        }
        fold * wrinkliness + if self.has_rib_hem { 0.007 * bump(y - self.rib_top - 0.04, 0.04) } else { 0.0 }
    }

    pub fn top_point(&self, y: f64, angle: f64, extra: f64) -> SkinPoint {
        let (person, seed, is_low_detail) = (self.person, self.seed, self.is_low_detail);
        let thickness = person.wear.thickness();
        let below_waist = max(0.0, 0.93 - y);
        let fold = if is_low_detail || person.wear == Wear::Skin { 0.0 } else { self.fold_depth(y, angle) };
        let base = if y > 1.46 { thickness * lerp(1.0, 0.6, smooth_step(1.46, 1.5, y)) } else { thickness };
        let hem = if person.is_tucked || person.wear == Wear::Skin {
            0.0
        } else {
            (if person.is_kid { 0.022 } else { 0.014 }) * smooth_step(1.02, 0.9, y)
        };
        let quilt = if person.wear == Wear::Puff && !is_low_detail { quilt_offset(y) } else { 0.0 };
        let mut point = torso_point(person, y, angle, base + hem + quilt + fold + extra, self.drape());
        if below_waist > 0.0 {
            let flare = person.flare.unwrap_or(1.0)
                * match person.coat {
                    CoatLength::Long => 0.17,
                    CoatLength::Hip => 0.09,
                    CoatLength::None => 0.05,
                };
            let waves = if is_low_detail { 0.0 } else { 0.34 * sin(angle * 5.0 + seed) + 0.22 * sin(angle * 3.0 - seed * 2.0) };
            let widening = 1.0 + below_waist * flare / 0.17 * (1.0 + waves);
            point[0] *= widening;
            point[2] *= widening;
        }
        point[3] = 1.0 + clamp(fold, -0.012, 0.0) * 26.0 - 0.3 * bump(y - 1.33, 0.09) * smooth_step(0.13, 0.18, point[0].abs());
        point
    }

    /// Голый торс в штанах цвета кожи не вылезает из бёдер.
    pub fn fit_skin(&self, mut ring: Ring) -> Ring {
        if !(self.person.has_skin_pants && self.person.wear == Wear::Skin) {
            return ring;
        }
        for point in &mut ring {
            let band = smooth_step(0.64, 0.72, point[1]) * smooth_step(1.14, 1.0, point[1]);
            if band > 0.0 {
                let fat_scale = 1.0 + 0.45 * self.person.fat;
                let radius = shared::math::length2(point[0] / (0.176 * pow(fat_scale, 0.7)), point[2] / (0.132 * fat_scale));
                if radius > 0.95 {
                    let shrink = lerp(1.0, 0.95 / radius, band);
                    point[0] *= shrink;
                    point[2] *= shrink;
                }
            }
        }
        ring
    }

    /// Точка спереди по x и высоте.
    pub fn front_point(&self, x: f64, y: f64, offset: f64, shade: f64) -> SkinPoint {
        let half_width = torso_section(self.person, y, self.drape())[0] + self.person.wear.thickness();
        let sin_angle = min(0.999, pow(x.abs() / half_width, 1.0 / SQUARENESS));
        let [x, y, z, _] = self.top_point(y, sign(x) * asin(sin_angle), offset);
        [x, y, z, shade]
    }

    pub fn surface_point(&self, y: f64, angle: f64, offset: f64, shade: f64) -> SkinPoint {
        let [x, y, z, _] = torso_point(self.person, y, angle, offset, 0.0);
        [x, y, z, shade]
    }
}
