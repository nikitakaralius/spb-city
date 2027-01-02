use std::sync::LazyLock;

use shared::js::{cos, max, pow, sin};
use shared::math::{clamp, clamp01, lerp};

use super::cloth::Wear;
use super::outfit::{BodyOptions, LegFit, Outfit, Shoe, Skirt};
use crate::people::mesh_builder::{
    Bones, Ends, Material, Paint, PersonMesh, Ring, SkinPoint, Slot, Spline, at, bump, paint, ring, smooth_step,
};

const RING_HEIGHTS: [f64; 17] = [0.955, 0.89, 0.83, 0.75, 0.66, 0.59, 0.54, 0.5, 0.455, 0.37, 0.29, 0.23, 0.18, 0.14, 0.105, 0.075, 0.045];

type Profile = LazyLock<Spline<5, 4>>;

static MALE: Profile = LazyLock::new(|| {
    Spline::new(&[
        [0.045, 0.097, 0.042, 0.052, -0.01],
        [0.1, 0.097, 0.0405, 0.0495, -0.01],
        [0.16, 0.097, 0.0425, 0.051, -0.012],
        [0.24, 0.097, 0.0505, 0.058, -0.017],
        [0.33, 0.0965, 0.0565, 0.065, -0.021],
        [0.4, 0.096, 0.057, 0.065, -0.018],
        [0.455, 0.095, 0.0555, 0.062, -0.009],
        [0.51, 0.095, 0.0595, 0.066, 0.001],
        [0.565, 0.094, 0.063, 0.07, 0.003],
        [0.65, 0.093, 0.072, 0.08, 0.004],
        [0.75, 0.091, 0.0815, 0.0905, 0.002],
        [0.84, 0.0885, 0.089, 0.1, -0.004],
        [0.9, 0.084, 0.09, 0.104, -0.008],
        [0.955, 0.077, 0.082, 0.1, -0.006],
    ])
});

static FEMALE: Profile = LazyLock::new(|| {
    Spline::new(&[
        [0.045, 0.097, 0.036, 0.044, -0.01],
        [0.1, 0.097, 0.0345, 0.0425, -0.01],
        [0.16, 0.097, 0.0365, 0.045, -0.013],
        [0.24, 0.097, 0.0455, 0.0535, -0.019],
        [0.33, 0.0965, 0.053, 0.0615, -0.022],
        [0.4, 0.096, 0.053, 0.0605, -0.018],
        [0.455, 0.095, 0.0515, 0.0575, -0.008],
        [0.51, 0.095, 0.0555, 0.0615, 0.001],
        [0.565, 0.094, 0.0605, 0.068, 0.004],
        [0.65, 0.0925, 0.0725, 0.0805, 0.004],
        [0.75, 0.09, 0.0845, 0.0925, 0.001],
        [0.84, 0.0885, 0.0925, 0.104, -0.006],
        [0.9, 0.085, 0.093, 0.108, -0.012],
        [0.955, 0.078, 0.084, 0.102, -0.008],
    ])
});

fn profile(is_female: bool) -> &'static Spline<5, 4> {
    if is_female { &FEMALE } else { &MALE }
}

/// Полуширина и полуглубина низа штанины, насколько её середина своя.
fn hem_size(fit: LegFit) -> [f64; 3] {
    match fit {
        LegFit::Wide => [0.084, 0.096, 1.0],
        LegFit::Regular => [0.06, 0.072, 0.8],
        LegFit::Slim => [0.047, 0.057, 0.25],
        LegFit::Tight => [0.043, 0.052, 0.0],
        LegFit::Sport => [0.06, 0.069, 0.7],
        LegFit::Roll => [0.054, 0.064, 0.6],
    }
}

/// Запас ширины штанины над ногой.
fn looseness(person: &BodyOptions) -> f64 {
    if person.skirt != Skirt::None {
        return 0.0;
    }
    match person.leg_fit {
        LegFit::Wide => 0.02,
        LegFit::Slim => -0.003,
        LegFit::Tight => -0.01,
        LegFit::Sport => 0.007,
        LegFit::Regular | LegFit::Roll => 0.005,
    }
}

fn has_tall_shoe(person: &BodyOptions) -> bool {
    matches!(person.shoe, Shoe::High | Shoe::Army)
}

fn has_boot(person: &BodyOptions) -> bool {
    matches!(person.shoe, Shoe::Boot | Shoe::High)
}

pub fn leg_bones(side: f64) -> impl Fn(&SkinPoint) -> Bones {
    let (thigh, foot) = if side > 0.0 { (7.0, 11.0) } else { (9.0, 12.0) };
    move |&[_, y, _, _]| {
        if y > 0.64 {
            [0.0, thigh, clamp01((0.965 - y) / 0.14)]
        } else if y > 0.12 {
            [thigh, thigh + 1.0, smooth_step(0.575, 0.43, y)]
        } else {
            [thigh + 1.0, foot, smooth_step(0.12, 0.05, y)]
        }
    }
}

/// Высоты колец ноги между верхом и низом.
pub fn leg_heights(top: f64, bottom: f64, is_low_detail: bool) -> Vec<f64> {
    let mut heights = vec![top];
    heights.extend(RING_HEIGHTS.iter().filter(|&&y| y < top - 0.012 && y > bottom + 0.012));
    heights.push(bottom);
    if is_low_detail {
        let last = heights.len() - 1;
        heights = heights.into_iter().enumerate().filter(|(i, _)| i % 4 == 0 || *i == last).map(|(_, y)| y).collect();
    }
    heights
}

/// Одна труба ноги: голая нога, чулок или штанина.
struct Leg {
    side: f64,
    top: f64,
    bottom: f64,
    looseness: f64,
    paint: Paint,
}

impl Leg {
    fn is_trouser(&self) -> bool {
        self.paint.material != Material::Skin && self.paint.slot != Slot::Legs
    }

    /// Сечение на высоте; ниже колена штанина расходится или сужается по крою.
    fn section(&self, person: &BodyOptions, y: f64, knee: [f64; 4]) -> [f64; 4] {
        let fit = person.leg_fit;
        let [x, radius_x, radius_z, z] = profile(person.is_female).at(y);
        if !self.is_trouser() || y >= 0.57 {
            return [x, radius_x, radius_z, z];
        }
        let hem = hem_size(if has_tall_shoe(person) { LegFit::Tight } else { fit });
        let blend = (0.57 - y) / 0.525;
        let pinch = if fit == LegFit::Sport && y < 0.12 && !has_tall_shoe(person) { 0.016 } else { 0.0 };
        let ease = if matches!(fit, LegFit::Slim | LegFit::Tight) { 0.003 } else { 0.006 };
        let widen = |radius: f64, knee: f64, hem: f64| max(radius + ease - self.looseness, lerp(knee, hem - self.looseness, blend)) - pinch;
        [x, widen(radius_x, knee[1], hem[0]), widen(radius_z, knee[2], hem[1]), lerp(z, lerp(knee[3], -0.012, blend), hem[2])]
    }

    /// Складка: колено, гармошка у щиколотки, стрелка на костюме.
    fn fold(&self, outfit: &Outfit, y: f64, row: usize, angle: f64) -> f64 {
        let (person, seed) = (outfit.person, outfit.seed);
        let (cosine, sine) = (cos(angle), sin(angle));
        let zigzag = if row % 2 == 1 { 1.0 } else { -1.0 };
        let mut fold = 0.0045 * bump(y - 0.5, 0.075) * sin(y * 105.0 + angle * 2.0 * self.side + seed) * (1.0 - 0.5 * cosine)
            + if self.looseness > -0.008 {
                0.0062
                    * smooth_step(if person.has_shorts { 0.0 } else { 0.27 }, 0.1, y)
                    * zigzag
                    * (0.55 + 0.45 * sin(angle + row as f64 * 1.3 + seed))
            } else {
                0.0
            }
            + 0.003 * sin(angle * 3.0 + y * 9.0 + seed) * smooth_step(0.95, 0.8, y);
        if person.pants_material == Some(Material::Suit) || person.wear == Wear::Suit {
            fold += 0.004 * bump(sine, 0.25) * if cosine > 0.0 { 1.0 } else { 0.6 };
        }
        fold
    }

    fn add(&self, mesh: &mut PersonMesh, outfit: &Outfit) {
        let (person, is_low_detail, side) = (outfit.person, outfit.is_low_detail, self.side);
        let sides = if is_low_detail { 6 } else { 12 };
        let child_scale = if person.is_kid { 1.06 } else { 1.0 };
        let is_trouser = self.is_trouser();
        let heights = leg_heights(self.top, self.bottom, is_low_detail);
        let knee = profile(person.is_female).at(0.57);
        let last = heights.len() - 1;
        let mut rings: Vec<Ring> = heights
            .iter()
            .enumerate()
            .map(|(row, &y)| {
                let [x, radius_x, radius_z, z] = self.section(person, y, knee);
                let tucked_in = if is_trouser && !person.is_tucked && person.wear != Wear::Skin {
                    0.016 * smooth_step(outfit.hem - 0.03, outfit.hem + 0.015, y)
                } else {
                    0.0
                };
                let offset = self.looseness * if y > 0.9 { 0.2 } else { 1.0 } - tucked_in;
                let drops_behind = self.bottom < 0.1 && row == last && !is_low_detail && is_trouser;
                outfit.fit_skin(ring(sides, |angle| {
                    let (cosine, sine) = (cos(angle), sin(angle));
                    let fold = if !is_low_detail && is_trouser { self.fold(outfit, y, row, angle) } else { 0.0 };
                    let girth = pow(outfit.fat_scale, 0.6) * child_scale;
                    [
                        side * x + sine * (radius_x * girth + offset + fold),
                        y - if drops_behind { 0.012 * max(0.0, -cosine) } else { 0.0 },
                        z + cosine * (radius_z * girth + offset + fold),
                        1.0 + clamp(fold, -0.008, 0.0) * 30.0,
                    ]
                }))
            })
            .collect();
        if !is_low_detail && is_trouser {
            let inside =
                rings[last].iter().map(|[x, y, z, _]| [side * 0.097 + (x - side * 0.097) * 0.8, y + 0.02, z * 0.8 - 0.002, 0.4]).collect();
            rings.push(inside);
        }
        mesh.skin_shaded(&rings, self.paint, leg_bones(side), Ends::Through, |point| {
            1.0 - 0.42 * smooth_step(0.05, 0.0, point[0] * side) * smooth_step(0.5, 0.86, point[1])
        });
    }
}

/// Подвёрнутый край джинсов.
fn add_rolled_cuff(mesh: &mut PersonMesh, outfit: &Outfit, side: f64) {
    let roll = if has_boot(outfit.person) { 0.2 } else { 0.135 };
    let [x, radius_x, radius_z, z] = profile(outfit.person.is_female).at(roll);
    let rings = [(roll - 0.002, 0.01), (roll - 0.004, 0.018), (roll + 0.036, 0.019), (roll + 0.038, 0.008)].map(|(y, offset)| {
        ring(if outfit.is_low_detail { 6 } else { 12 }, |angle| {
            at(side * x + sin(angle) * (radius_x + offset), y, z + cos(angle) * (radius_z + offset))
        })
    });
    mesh.skin(&rings, paint(Slot::Pants, Material::Roll), leg_bones(side), Ends::Through);
}

/// Голая нога, чулок или штанина.
pub fn add_legs(mesh: &mut PersonMesh, outfit: &Outfit, side: f64) {
    let person = outfit.person;
    let is_rolled = person.leg_fit == LegFit::Roll;
    let (is_boot, has_skirt) = (has_boot(person), outfit.has_skirt());
    if has_skirt || person.has_shorts || (is_rolled && !is_boot) {
        let leg = Leg {
            side,
            top: match person.skirt {
                _ if is_rolled => 0.3,
                _ if person.has_shorts => 0.56,
                Skirt::Long => 0.6,
                _ => 0.76,
            },
            bottom: if is_boot {
                0.15
            } else if person.shoe == Shoe::Heel {
                0.085
            } else {
                0.06
            },
            looseness: if has_skirt { -0.004 } else { 0.0 },
            paint: if person.has_stockings { paint(Slot::Legs, Material::Tee) } else { paint(Slot::Skin, Material::Skin) },
        };
        leg.add(mesh, outfit);
    }
    if has_skirt {
        return;
    }
    let leg = Leg {
        side,
        top: 0.955,
        bottom: if person.has_shorts {
            0.56
        } else if has_tall_shoe(person) {
            0.37
        } else if is_rolled {
            if is_boot { 0.2 } else { 0.135 }
        } else {
            0.045
        },
        looseness: looseness(person) + if person.has_shorts { 0.014 } else { 0.0 },
        paint: outfit.pants_paint(),
    };
    leg.add(mesh, outfit);
    if is_rolled && !outfit.is_low_detail && !person.has_shorts {
        add_rolled_cuff(mesh, outfit, side);
    }
}
