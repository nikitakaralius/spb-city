use shared::js::{cos, pow, sign, sin};

use super::outfit::{BodyOptions, LegFit, Shoe, Skirt};
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Ring, SkinPoint, Slot, at, bump, paint, ring, round_ring, smooth_step};

/// Сечения вдоль стопы: z, полуширина, высота верха.
const SNEAKER: [[f64; 3]; 10] = [
    [-0.084, 0.014, 0.05],
    [-0.078, 0.028, 0.068],
    [-0.052, 0.0365, 0.086],
    [-0.01, 0.038, 0.094],
    [0.035, 0.0395, 0.088],
    [0.07, 0.043, 0.07],
    [0.11, 0.0475, 0.052],
    [0.145, 0.0455, 0.043],
    [0.17, 0.036, 0.034],
    [0.184, 0.018, 0.02],
];
const DRESS_SHOE: [[f64; 3]; 10] = [
    [-0.084, 0.013, 0.05],
    [-0.078, 0.026, 0.066],
    [-0.052, 0.034, 0.082],
    [-0.01, 0.035, 0.088],
    [0.035, 0.037, 0.08],
    [0.07, 0.041, 0.058],
    [0.112, 0.045, 0.043],
    [0.152, 0.0395, 0.034],
    [0.18, 0.0275, 0.027],
    [0.196, 0.011, 0.016],
];

struct Foot<'a> {
    side: f64,
    person: &'a BodyOptions,
    is_low_detail: bool,
    sections: Vec<[f64; 3]>,
    x: f64,
    sole_height: f64,
    width_scale: f64,
    length_scale: f64,
}

impl<'a> Foot<'a> {
    fn new(side: f64, person: &'a BodyOptions, is_low_detail: bool) -> Self {
        let profile = if matches!(person.shoe, Shoe::Shoe | Shoe::Heel) { DRESS_SHOE } else { SNEAKER };
        Self {
            side,
            person,
            is_low_detail,
            sections: if is_low_detail { [0, 2, 4, 6, 7, 9].map(|i| profile[i]).to_vec() } else { profile.to_vec() },
            x: side * 0.098,
            sole_height: match person.shoe {
                Shoe::Heel => 0.007,
                Shoe::Boot | Shoe::High | Shoe::Army => 0.026,
                Shoe::Shoe => 0.014,
                Shoe::Sneaker => 0.024,
            },
            width_scale: if person.is_female { 0.9 } else { 1.0 } * if person.is_kid { 1.06 } else { 1.0 },
            length_scale: if person.is_female {
                0.94
            } else if person.is_kid {
                0.92
            } else {
                1.0
            },
        }
    }

    fn is_boot(&self) -> bool {
        matches!(self.person.shoe, Shoe::Boot | Shoe::High | Shoe::Army)
    }

    fn is_sneaker(&self) -> bool {
        self.person.shoe == Shoe::Sneaker
    }

    fn bones(&self) -> [f64; 3] {
        let foot = if self.side > 0.0 { 11.0 } else { 12.0 };
        [foot, foot, 0.0]
    }

    fn heel_lift(&self, z: f64) -> f64 {
        if self.person.shoe == Shoe::Heel { 0.048 * smooth_step(0.085, -0.015, z) } else { 0.0 }
    }

    fn center_x(&self, z: f64) -> f64 {
        self.x + self.side * 0.005 * smooth_step(0.03, 0.15, z)
    }

    fn add_upper(&self, mesh: &mut PersonMesh) {
        let sides = if self.is_low_detail { 6 } else { 9 };
        let lift = if self.is_boot() { 0.01 } else { 0.0 };
        let section = |&[z, half_width, height]: &[f64; 3]| {
            ring(sides, |angle| {
                let sine = sin(angle);
                let up = -cos(angle);
                let exponent = if up < 0.0 { 0.55 } else { 0.95 };
                [
                    self.center_x(z) + sign(sine) * pow(sine.abs(), exponent) * half_width * self.width_scale,
                    self.sole_height - 0.003 + self.heel_lift(z) + (height + lift) * (1.0 + up) / 2.0,
                    z * self.length_scale,
                    0.72 + 0.28 * smooth_step(0.0, 0.04, (1.0 + up) * height / 2.0),
                ]
            })
        };
        let rings: Vec<Ring> = self.sections.iter().map(section).collect();
        let material = if self.is_sneaker() { Material::Tee } else { Material::Leather };
        mesh.skin(&rings, paint(Slot::Shoes, material), self.bones(), Ends::CapBoth);
    }

    fn add_sole(&self, mesh: &mut PersonMesh) {
        let outline: Vec<[f64; 2]> = self
            .sections
            .iter()
            .map(|[z, half_width, _]| [half_width * self.width_scale + 0.0025, z * (1.0 + 0.018) * self.length_scale])
            .collect();
        let edge: Vec<[f64; 2]> = outline.iter().copied().chain(outline.iter().rev().map(|[x, z]| [-x, *z])).collect();
        let layer = |y: f64, width: f64| -> Ring {
            edge.iter().map(|&[x, z]| at(self.center_x(z) + x * width, y + self.heel_lift(z), z)).collect()
        };
        let rings = [layer(0.0, 0.93), layer(0.004, 1.0), layer(self.sole_height * 0.85, 1.0), layer(self.sole_height + 0.003, 0.93)];
        let slot = if self.is_sneaker() { Slot::Light } else { Slot::Dark };
        mesh.skin(&rings, paint(slot, Material::Rubber).shaded(0.85), self.bones(), Ends::CapStart);
    }

    fn add_heel(&self, mesh: &mut PersonMesh) {
        let sides = if self.is_low_detail { 4 } else { 7 };
        let rings =
            [(0.0, 0.01), (0.03, 0.011), (0.056, 0.022)].map(|(y, radius)| round_ring(y, self.x, -0.056 + y * 0.12, radius, radius, sides));
        mesh.skin(&rings, paint(Slot::Dark, Material::Gloss), self.bones(), Ends::CapStart);
    }

    fn add_bootleg(&self, mesh: &mut PersonMesh) {
        let (person, side) = (self.person, self.side);
        let is_under_trousers =
            person.skirt == Skirt::None && !person.has_shorts && matches!(person.leg_fit, LegFit::Regular | LegFit::Wide | LegFit::Sport);
        let (top, heights): (f64, &[f64]) = match person.shoe {
            Shoe::Boot if is_under_trousers => (0.13, &[0.085, 0.11, 0.13]),
            Shoe::Boot => (0.23, &[0.085, 0.12, 0.155, 0.195, 0.23]),
            _ => (0.42, &[0.085, 0.12, 0.155, 0.2, 0.27, 0.34, 0.39, 0.42]),
        };
        let sides = if self.is_low_detail { 6 } else { 11 };
        let mut rings: Vec<Ring> = heights
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                let zigzag = if i % 2 == 1 { 1.0 } else { -1.0 };
                let crease = if self.is_low_detail { 0.0 } else { 0.004 * smooth_step(0.3, 0.12, y) * zigzag };
                round_ring(
                    y,
                    side * 0.097,
                    -0.01 - 0.012 * bump(y - 0.34, 0.12),
                    0.047 + 0.018 * smooth_step(0.12, 0.34, y) + crease,
                    0.058 + 0.016 * smooth_step(0.12, 0.34, y) + crease,
                    sides,
                )
            })
            .collect();
        let widening = smooth_step(0.2, 0.4, top);
        rings.push(round_ring(top + 0.001, side * 0.097, -0.012, 0.05 + 0.012 * widening, 0.058 + 0.01 * widening, sides));
        rings.push(round_ring(top - 0.02, side * 0.097, -0.012, 0.044, 0.05, sides));
        let (shin, foot) = if side > 0.0 { (8.0, 11.0) } else { (10.0, 12.0) };
        let bones = |point: &SkinPoint| [shin, foot, smooth_step(0.17, 0.09, point[1])];
        mesh.skin(&rings, paint(Slot::Shoes, Material::Leather), bones, Ends::Through);
    }

    fn add_laces(&self, mesh: &mut PersonMesh) {
        let slot = if self.is_sneaker() { Slot::Light } else { Slot::Dark };
        for (index, height) in [0.0835, 0.074, 0.0645].into_iter().enumerate() {
            let z = 0.048 + index as f64 * 0.02;
            let y = self.sole_height - 0.003 + height + if self.is_boot() { 0.009 } else { 0.0 };
            let path = [
                [self.x - 0.019 * self.width_scale, y - 0.006, z, 0.0022],
                [self.x + if index % 2 == 1 { 0.004 } else { -0.004 }, y + 0.002, z + 0.002, 0.0026],
                [self.x + 0.019 * self.width_scale, y - 0.006, z, 0.0022],
            ];
            mesh.tube(&path, paint(slot, Material::Plain), self.bones(), 3);
        }
    }
}

/// Обувь: кроссовки, туфли, каблуки, сапоги.
pub fn add_shoe(mesh: &mut PersonMesh, side: f64, person: &BodyOptions, is_low_detail: bool) {
    let foot = Foot::new(side, person, is_low_detail);
    foot.add_upper(mesh);
    foot.add_sole(mesh);
    if person.shoe == Shoe::Heel {
        foot.add_heel(mesh);
    }
    if foot.is_boot() {
        foot.add_bootleg(mesh);
    }
    if !is_low_detail && matches!(person.shoe, Shoe::Sneaker | Shoe::Boot) {
        foot.add_laces(mesh);
    }
}
