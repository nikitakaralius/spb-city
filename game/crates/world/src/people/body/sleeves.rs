use shared::js::{cos, or, pow, sin};
use shared::math::{clamp, clamp01, length2, lerp};

use super::cloth::Wear;
use super::outfit::{BodyOptions, Outfit, Sleeve};
use super::torso_surface::quilt_offset;
use crate::people::mesh_builder::{Ends, Material, Paint, PersonMesh, Ring, SkinPoint, Slot, bump, paint, ring, smooth_step};

/// Сечение рукава: x, y, полуширина, полуглубина.
pub type Section = [f64; 4];

const SECTIONS: [Section; 14] = [
    [0.112, 1.424, 0.034, 0.036],
    [0.146, 1.429, 0.039, 0.047],
    [0.173, 1.418, 0.0465, 0.055],
    [0.193, 1.39, 0.0495, 0.0575],
    [0.205, 1.352, 0.049, 0.057],
    [0.211, 1.3, 0.0455, 0.053],
    [0.217, 1.245, 0.0425, 0.049],
    [0.221, 1.195, 0.041, 0.0465],
    [0.224, 1.155, 0.041, 0.0465],
    [0.226, 1.115, 0.0405, 0.0465],
    [0.228, 1.06, 0.038, 0.0435],
    [0.2295, 1.01, 0.0345, 0.0395],
    [0.2305, 0.965, 0.0305, 0.0345],
    [0.231, 0.925, 0.0275, 0.0315],
];
/// Первые сечения лежат на плече и нужны любому рукаву от плеча.
const SHOULDER_SECTIONS: usize = 3;

/// Сечение и его место в таблице; у добавленного на нижнем краю места нет.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SleeveSection {
    pub section: Section,
    index: Option<usize>,
}

/// Сечения между двумя высотами, на нижнем краю добавлено промежуточное.
pub fn sleeve_sections(top: f64, bottom: f64) -> Vec<SleeveSection> {
    let mut sections: Vec<SleeveSection> = SECTIONS
        .iter()
        .enumerate()
        .filter(|(index, [_, y, ..])| (*y <= top + 0.000001 && *y >= bottom - 0.000001) || (*index < SHOULDER_SECTIONS && top > 1.45))
        .map(|(index, &section)| SleeveSection { section, index: Some(index) })
        .collect();
    if let Some(&SleeveSection { section: last, index: Some(index) }) = sections.last()
        && last[1] > bottom + 0.012
    {
        let section = SECTIONS.get(index + 1).map_or([last[0] + 0.0005, bottom, last[2], last[3]], |next| {
            let t = (last[1] - bottom) / (last[1] - next[1]);
            std::array::from_fn(|i| lerp(last[i], next[i], t))
        });
        sections.push(SleeveSection { section, index: None });
    }
    sections
}

fn arm_scale(person: &BodyOptions) -> f64 {
    let scale = if person.is_kid {
        0.84
    } else if person.is_female {
        0.83
    } else {
        0.98
    };
    scale * if person.fat < 0.0 { 1.0 + 0.2 * person.fat } else { 1.0 }
}

fn shoulder_shift(person: &BodyOptions) -> f64 {
    if person.is_kid {
        -0.02
    } else if person.is_female {
        -0.014
    } else {
        -0.009
    }
}

struct SleeveShape {
    top: f64,
    bottom: f64,
    extra_radius: f64,
    paint: Paint,
    /// Подворот края внутрь; `None`: края нет.
    cuff_lift: Option<f64>,
    cuff_flare: f64,
    is_quilted: bool,
}

impl SleeveShape {
    const fn new(top: f64, bottom: f64, extra_radius: f64, paint: Paint) -> Self {
        Self { top, bottom, extra_radius, paint, cuff_lift: Some(0.004), cuff_flare: 0.0, is_quilted: false }
    }

    /// Кольца: толщина ткани, складки у локтя и запястья.
    fn rings(&self, outfit: &Outfit, side: f64, used: &[SleeveSection]) -> Vec<Ring> {
        let (person, is_low_detail, fat_scale, seed) = (outfit.person, outfit.is_low_detail, outfit.fat_scale, outfit.seed);
        let wrinkliness = person.wear.wrinkliness();
        let (extra_radius, shift) = (self.extra_radius, shoulder_shift(person));
        let ring_of = |(i, &SleeveSection { section: [x, y, radius_x, radius_z], index }): (usize, &SleeveSection)| {
            let previous = match index {
                Some(index) if index > 0 => SECTIONS[index - 1],
                _ => used[i.saturating_sub(1)].section,
            };
            let next = match index {
                Some(index) if index < SECTIONS.len() - 1 => SECTIONS[index + 1],
                _ => used[(i + 1).min(used.len() - 1)].section,
            };
            let (dx, dy) = (next[0] - previous[0], next[1] - previous[1]);
            let length = or(length2(dx, dy), 1.0);
            let (dx, dy) = (dx / length, dy / length);
            let girth = arm_scale(person) * pow(fat_scale, if y > 1.25 { 0.6 } else { 0.4 });
            let taper = if y > 1.4 { lerp(0.45, 1.0, smooth_step(1.45, 1.4, y)) } else { 1.0 };
            let z = if y < 1.12 { 0.007 * smooth_step(1.12, 1.0, y) } else { -0.003 };
            ring(if is_low_detail { 5 } else { 10 }, |angle| {
                let (cosine, sine) = (cos(angle), sin(angle));
                let mut extra = extra_radius * taper + self.cuff_flare * smooth_step(1.36, self.bottom, y);
                if !is_low_detail && extra_radius != 0.0 {
                    extra += if self.is_quilted {
                        quilt_offset(y) * 0.8 * smooth_step(1.45, 1.36, y)
                    } else {
                        wrinkliness
                            * (0.005 * bump(y - 1.145, 0.06) * sin(y * 118.0 + angle + seed) * (1.0 + 0.8 * cosine)
                                + 0.0055 * smooth_step(1.04, 0.95, y) * sin(y * 150.0 + angle * 2.0 + side * seed)
                                + 0.0025 * sin(angle * 3.0 + y * 14.0 + seed))
                    };
                }
                let (normal_x, normal_y) = (-dy * sine, dx * sine);
                let (radius_x, radius_z) = (radius_x * girth + extra, radius_z * girth + extra);
                [
                    side * (x + shift + normal_x * radius_x),
                    y + normal_y * radius_x,
                    z + cosine * radius_z,
                    1.0 + clamp(extra - extra_radius * taper, -0.008, 0.0) * 30.0,
                ]
            })
        };
        used.iter().enumerate().map(ring_of).collect()
    }

    fn add(&self, mesh: &mut PersonMesh, outfit: &Outfit, side: f64) {
        let shift = shoulder_shift(outfit.person);
        let (upper_arm, hand) = if side > 0.0 { (3.0, 20.0) } else { (5.0, 21.0) };
        let bones = |&[x, y, _, _]: &SkinPoint| {
            if y > 1.24 {
                [1.0, upper_arm, clamp01(smooth_step(-0.1, 1.1, (x.abs() - shift - 0.145) / 0.06 + (1.43 - y) / 0.1))]
            } else if y > 1.0 {
                [upper_arm, upper_arm + 1.0, smooth_step(1.22, 1.08, y)]
            } else {
                [upper_arm + 1.0, hand, smooth_step(0.965, 0.89, y)]
            }
        };
        let mut used = sleeve_sections(self.top, self.bottom);
        if outfit.is_low_detail {
            let last = used.len() - 1;
            used = used.into_iter().enumerate().filter(|(i, _)| i % 3 == 1 || *i == 0 || *i == last).map(|(_, section)| section).collect();
        }
        let mut rings = self.rings(outfit, side, &used);
        if let Some(lift) = self.cuff_lift {
            let center = side * (used[used.len() - 1].section[0] + shift);
            let inside = rings[rings.len() - 1]
                .iter()
                .map(|[x, y, z, _]| [(x - center) * 0.72 + center, y + lift, z * 0.72 + 0.002, 0.45])
                .collect();
            rings.push(inside);
        }
        mesh.skin_shaded(&rings, self.paint, bones, Ends::CapStart, |point| {
            1.0 - 0.35 * bump(point[1] - 1.34, 0.08) * smooth_step(0.195, 0.155, point[0].abs())
        });
    }
}

/// Рукава или голая рука.
pub fn add_sleeves(mesh: &mut PersonMesh, outfit: &Outfit, side: f64) {
    let (person, slot, wear) = (outfit.person, outfit.top_slot, outfit.person.wear);
    let thickness = wear.thickness();
    if person.sleeve != Sleeve::Long {
        let top = if person.sleeve == Sleeve::Short { 1.33 } else { 1.6 };
        let arm = SleeveShape::new(top, 0.925, 0.0, paint(Slot::Skin, Material::Skin));
        SleeveShape { cuff_lift: None, ..arm }.add(mesh, outfit, side);
    }
    if person.sleeve == Sleeve::Short {
        let (flare, material) = if wear == Wear::Shirt { (0.002, Material::Tee) } else { (0.007, wear.material()) };
        let sleeve = SleeveShape::new(1.6, 1.235, thickness + 0.001, paint(slot, material));
        SleeveShape { cuff_lift: Some(0.02), cuff_flare: flare, ..sleeve }.add(mesh, outfit, side);
    }
    if person.sleeve != Sleeve::Long {
        return;
    }
    let material = match wear {
        Wear::Zip | Wear::Suit | Wear::Coat => Material::Plain,
        Wear::Shirt => Material::Tee,
        _ => wear.material(),
    };
    let has_cuff = outfit.has_rib_hem || wear == Wear::Puff;
    let bottom = if has_cuff {
        0.965
    } else if wear == Wear::Suit {
        0.945
    } else {
        0.925
    };
    let looseness = thickness * if person.is_female { 0.5 } else { 0.6 } + 0.003;
    let sleeve = SleeveShape::new(1.6, bottom, looseness, paint(slot, material));
    SleeveShape { is_quilted: wear == Wear::Puff, ..sleeve }.add(mesh, outfit, side);
    if outfit.is_low_detail {
        return;
    }
    let cuff = if has_cuff {
        SleeveShape::new(0.985, 0.925, 0.0045, paint(slot, Material::Rib))
    } else if wear == Wear::Suit {
        SleeveShape::new(0.985, 0.928, 0.0035, paint(Slot::Light, Material::Plain))
    } else if wear == Wear::Plaid {
        SleeveShape::new(0.985, 0.925, 0.0065, paint(slot, Material::Plaid))
    } else {
        return;
    };
    cuff.add(mesh, outfit, side);
}
