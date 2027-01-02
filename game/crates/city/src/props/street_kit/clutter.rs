//! Урны, знаки, тумбы, шкафы, паркоматы, самокаты, мусорные баки.

use std::f64::consts::PI;

use shared::js::{cos, sin};
use shared::math::length2;

use super::StreetKit;
use crate::props::loose::{LooseKind, LooseProp};
use crate::props::mesh::{Coat, DetailedMesh, Mesh, Vertex, fine, matte};
use crate::props::shapes::{Frame, Panel, Shapes, lift};

const POLE: Coat = matte(92.0, 96.0, 98.0);
const SIGN_RED: Coat = matte(186.0, 34.0, 34.0);
const SIGN_BACK: Coat = matte(120.0, 122.0, 122.0);
const LETTER: Coat = matte(238.0, 240.0, 240.0);
const PARKING_BLUE: Coat = matte(30.0, 74.0, 168.0);
const TURNS: [f64; 2] = [0.0, PI];

impl<Solid: DetailedMesh, Ground: Mesh> StreetKit<'_, Solid, Ground> {
    pub(super) fn litter_bin(&mut self, frame: &Frame, z: f64, seed: f64) {
        if let Some([x, y]) = self.loose_origin {
            self.spots.loose.push(LooseProp { kind: LooseKind::LitterBin, at: [frame.x + x, frame.y + y], yaw: seed * 6.3, seed });
            return;
        }
        let coat = if seed < 0.5 { matte(44.0, 48.0, 48.0) } else { matte(84.0, 88.0, 86.0) };
        self.solids.tube(lift(frame.center(), z), [0.17, 0.24], 0.72, 7, coat);
        self.solids.cylinder(lift(frame.center(), z + 0.72), [0.26, 0.26], 0.05, 7, coat.shaded(0.7));
    }

    pub(super) fn road_sign(&mut self, frame: &Frame, z: f64, seed: f64) {
        let yaw = frame.yaw;
        let center = frame.center();
        self.solids.add_box(lift(center, z), yaw, [0.03, 0.03], 2.75, POLE);
        let sign_z = z + 2.45;
        let panel = Panel { center, yaw, half_width: 0.31, bottom: sign_z - 0.31, top: sign_z + 0.31, depth: 0.04 };
        if seed < 0.62 {
            let at = lift(center, sign_z);
            self.solids.disc(at, yaw + PI, 0.31, -0.04, 14, SIGN_BACK);
            self.solids.disc(at, yaw, 0.31, 0.04, 14, SIGN_RED);
            self.solids.disc(at, yaw, 0.25, 0.06, 14, matte(34.0, 72.0, 158.0));
            self.sign_stroke(frame, sign_z, [-0.17, 0.17], [0.17, -0.17]);
            if seed < 0.4 {
                self.sign_stroke(frame, sign_z, [-0.17, -0.17], [0.17, 0.17]);
            }
        } else {
            self.solids.panel(Panel { yaw: yaw + PI, depth: -0.04, ..panel }, SIGN_BACK);
            self.solids.panel(panel, PARKING_BLUE);
            for [along, bottom, half_width, height] in
                [[-0.1, -0.2, 0.035, 0.4], [0.0, 0.13, 0.1, 0.07], [0.0, -0.03, 0.1, 0.07], [0.1, -0.03, 0.035, 0.23]]
            {
                self.letter_bar(frame, along, [sign_z + bottom, sign_z + bottom + height], half_width);
            }
        }
        if seed * 7.0 % 1.0 < 0.4 {
            self.solids.panel(Panel { half_width: 0.3, bottom: sign_z - 0.56, top: sign_z - 0.35, ..panel }, matte(232.0, 234.0, 232.0));
        }
    }

    fn sign_stroke(&mut self, frame: &Frame, sign_z: f64, from: [f64; 2], to: [f64; 2]) {
        let length = length2(to[0] - from[0], to[1] - from[1]);
        let along = -(to[1] - from[1]) / length * 0.03;
        let up = (to[0] - from[0]) / length * 0.03;
        let Frame { x, y, cos, sin, .. } = *frame;
        let corner = |a: f64, b: f64| {
            Vertex::new([x + cos * a + sin * 0.08, y + sin * a - cos * 0.08], sign_z + b, [sin, 0.0, cos], SIGN_RED)
        };
        self.solids.add_face([
            corner(from[0] - along, from[1] - up),
            corner(to[0] - along, to[1] - up),
            corner(to[0] + along, to[1] + up),
            corner(from[0] + along, from[1] + up),
        ]);
    }

    /// Полоска буквы «P».
    fn letter_bar(&mut self, frame: &Frame, along: f64, [bottom, top]: [f64; 2], half_width: f64) {
        let center = [frame.x + frame.cos * along, frame.y + frame.sin * along];
        self.solids.panel(Panel { center, yaw: frame.yaw, half_width, bottom, top, depth: 0.06 }, LETTER);
    }

    pub(super) fn advert_column(&mut self, frame: &Frame, z: f64, seed: f64) {
        const ROOF: Coat = matte(48.0, 56.0, 52.0);
        let center = frame.center();
        self.solids.cylinder(lift(center, z), [0.82, 0.82], 0.35, 12, matte(70.0, 74.0, 72.0));
        self.solids.tube(lift(center, z + 0.35), [0.72, 0.72], 2.35, 12, Coat::poster(seed));
        self.solids.cylinder(lift(center, z + 2.7), [0.86, 0.86], 0.16, 12, ROOF);
        self.solids.cylinder(lift(center, z + 2.86), [0.8, 0.2], 0.5, 12, ROOF);
    }

    pub(super) fn light_box(&mut self, frame: &Frame, z: f64, seed: f64) {
        const CASE: Coat = matte(58.0, 62.0, 64.0);
        let (center, yaw) = (frame.center(), frame.yaw);
        self.solids.add_box(lift(center, z), yaw, [0.22, 0.09], 0.55, CASE);
        self.solids.add_box(lift(center, z + 0.55), yaw, [0.68, 0.1], 1.95, CASE);
        let panel = Panel { center, yaw, half_width: 0.6, bottom: z + 0.63, top: z + 2.42, depth: 0.12 };
        self.solids.two_sided_panel(panel, Coat::poster(seed));
    }

    /// Уличный электрошкаф.
    pub(super) fn cabinet(&mut self, frame: &Frame, z: f64, seed: f64) {
        const DARK: Coat = matte(44.0, 48.0, 46.0);
        let coat = if seed < 0.4 {
            matte(120.0, 128.0, 122.0)
        } else if seed < 0.7 {
            matte(166.0, 166.0, 158.0)
        } else {
            matte(96.0, 108.0, 104.0)
        };
        let (center, yaw) = (frame.center(), frame.yaw);
        let half_width = 0.42 + seed * 0.2;
        let height = 1.15 + seed * 0.3;
        self.solids.add_box(lift(center, z), yaw, [half_width, 0.2], height, coat);
        self.solids.add_box(lift(center, z), yaw, [half_width + 0.05, 0.25], 0.09, matte(92.0, 90.0, 86.0));
        self.solids.add_box(lift(center, z + height), yaw, [half_width + 0.05, 0.25], 0.05, coat.shaded(0.8));
        for turn in TURNS {
            let side = if turn == 0.0 { 1.0 } else { -1.0 };
            let mut panel = |along: f64, across: f64, half_width: f64, [bottom, top]: [f64; 2], depth: f64, coat: Coat| {
                let center = frame.at(along * side, -across * side);
                self.solids.panel(Panel { center, yaw: yaw + turn, half_width, bottom, top, depth }, coat);
            };
            panel(0.0, 0.2, half_width - 0.04, [z + 0.16, z + height - 0.05], 0.012, coat.brightened(1.07));
            panel(0.0, 0.214, 0.007, [z + 0.16, z + height - 0.05], 0.004, DARK);
            for k in 0..4 {
                let k = f64::from(k);
                for offset in [-0.5, 0.5] {
                    let slit = [z + height - 0.2 - k * 0.05, z + height - 0.18 - k * 0.05];
                    panel(offset * half_width, 0.214, half_width * 0.3, slit, 0.004, DARK);
                }
            }
            panel(0.05, 0.214, 0.014, [z + height * 0.5, z + height * 0.5 + 0.13], 0.02, DARK);
            let warning = if seed < 0.5 { matte(222.0, 196.0, 60.0) } else { matte(214.0, 214.0, 208.0) };
            panel(-half_width * 0.5, 0.214, 0.1, [z + height * 0.42, z + height * 0.42 + 0.14], 0.004, warning);
            if seed * 7.0 % 1.0 > 0.4 {
                panel(half_width * 0.45, 0.214, 0.14, [z + 0.42, z + 0.6], 0.004, matte(232.0, 228.0, 214.0));
            }
            panel(0.0, 0.214, half_width - 0.05, [z + 0.16, z + 0.22], 0.003, matte(104.0, 74.0, 52.0));
        }
    }

    pub(super) fn parking_meter(&mut self, frame: &Frame, z: f64) {
        let (center, yaw) = (frame.center(), frame.yaw);
        self.solids.add_box(lift(center, z), yaw, [0.17, 0.14], 1.55, matte(40.0, 58.0, 96.0));
        let screen = Panel { center, yaw, half_width: 0.13, bottom: z + 0.95, top: z + 1.4, depth: 0.16 };
        self.solids.panel(screen, matte(196.0, 204.0, 210.0));
        self.solids.add_box(lift(center, z + 1.55), yaw, [0.03, 0.03], 0.5, POLE);
        let sign = Panel { half_width: 0.17, bottom: z + 2.05, top: z + 2.39, depth: 0.04, ..screen };
        self.solids.two_sided_panel(sign, PARKING_BLUE);
        for turn in TURNS {
            let face = Frame::new(center, yaw + turn);
            for [along, bottom, half_width, height] in
                [[-0.05, -0.11, 0.02, 0.22], [0.005, 0.07, 0.055, 0.04], [0.005, -0.02, 0.055, 0.04], [0.06, -0.02, 0.02, 0.13]]
            {
                self.letter_bar(&face, along, [z + 2.22 + bottom, z + 2.22 + bottom + height], half_width);
            }
        }
    }

    pub(super) fn scooters(&mut self, frame: &Frame, z: f64, seed: f64) {
        if let Some([x, y]) = self.loose_origin {
            for i in 0..3 + (seed * seed * 8.0) as u32 {
                let i = f64::from(i);
                let yaw = frame.yaw + PI / 2.0 + (seed * (i + 3.0) * 7.0 % 1.0 - 0.5) * 0.16;
                let at = [frame.x + x + frame.cos * i * 0.52, frame.y + y + frame.sin * i * 0.52];
                self.spots.loose.push(LooseProp { kind: LooseKind::Scooter, at, yaw: PI / 2.0 - yaw, seed });
            }
            return;
        }
        const DARK: Coat = fine(28.0, 29.0, 32.0);
        let coat = if seed < 0.7 { fine(236.0, 190.0, 30.0) } else { fine(214.0, 216.0, 214.0) };
        for i in 0..2 + (seed * 4.0) as u32 {
            let i = f64::from(i);
            let [x, y] = [frame.x + frame.cos * i * 0.48, frame.y + frame.sin * i * 0.48];
            let yaw = frame.yaw + PI / 2.0 + (seed * (i + 3.0) * 7.0 % 1.0 - 0.5) * 0.3;
            let (c, s) = (cos(yaw), sin(yaw));
            let along = |offset: f64| [x + c * offset, y + s * offset];
            self.solids.add_box(lift([x, y], z + 0.12), yaw, [0.48, 0.075], 0.07, DARK);
            self.solids.add_box(lift(along(0.5), z + 0.15), yaw, [0.025, 0.025], 1.0, coat);
            self.solids.add_box(lift(along(0.5), z + 1.12), yaw, [0.025, 0.24], 0.04, DARK);
            for wheel in [-0.5, 0.52] {
                self.solids.add_box(lift(along(wheel), z), yaw, [0.11, 0.025], 0.2, fine(22.0, 22.0, 24.0));
            }
        }
    }

    /// Площадка с мусорными баками за забором.
    pub(super) fn garbage_bins(&mut self, frame: &Frame, z: f64, seed: f64) {
        let yaw = frame.yaw;
        let count = 3 + (seed * 2.9) as u32;
        let half_width = f64::from(count) * 0.72 + 0.3;
        let wall = if seed < 0.5 { matte(74.0, 104.0, 84.0) } else { matte(136.0, 140.0, 142.0) };
        self.solids.add_box(frame.lift(0.0, 0.95, z), yaw, [half_width, 0.04], 1.7, wall);
        for side in [-1.0, 1.0] {
            self.solids.add_box(frame.lift(side * half_width, 0.1, z), yaw, [0.04, 0.85], 1.7, wall);
        }
        self.bins_fence(frame, z, seed, half_width, wall);
        for i in 0..count {
            let along = (f64::from(i) - f64::from(count - 1) / 2.0) * 1.42;
            let roll = seed * f64::from(i + 2) * 5.0 % 1.0;
            let coat = if i == count - 1 {
                matte(42.0, 86.0, 150.0)
            } else if roll < 0.6 {
                matte(60.0, 92.0, 70.0)
            } else {
                matte(112.0, 116.0, 116.0)
            };
            self.solids.add_box(frame.lift(along, 0.25, z + 0.12), yaw, [0.58, 0.44], 0.98, coat);
            let lid = if roll < 0.5 { matte(34.0, 38.0, 38.0) } else { coat };
            self.solids.add_box(frame.lift(along, 0.27, z + 1.1), yaw, [0.6, 0.47], 0.09 + roll * 0.12, lid);
            if roll > 0.55 {
                self.solids.add_box(frame.lift(along + 0.1, -0.55, z), yaw + roll, [0.24, 0.2], 0.34, matte(26.0, 27.0, 30.0));
            }
        }
    }

    fn bins_fence(&mut self, frame: &Frame, z: f64, seed: f64, half_width: f64, wall: Coat) {
        let yaw = frame.yaw;
        let dark = wall.shaded(0.72);
        let light = wall.brightened(1.2);
        let slat = |center: [f64; 2], yaw: f64| Panel { center, yaw, half_width: 0.035, bottom: z + 0.06, top: z + 1.62, depth: 0.004 };
        let slats = shared::js::round(half_width / 0.17);
        for i in 0..slats as u32 {
            let along = (f64::from(i) + 0.5) / slats * 2.0 * half_width - half_width;
            self.solids.panel(slat(frame.at(along, 0.995), yaw + PI), if i % 2 == 1 { dark } else { light });
        }
        for side in [-1.0, 1.0] {
            for i in 0..5 {
                let center = frame.at(side * (half_width + 0.045), -0.6 + f64::from(i) * 0.34);
                self.solids.panel(slat(center, yaw + side * PI / 2.0), if i % 2 == 1 { dark } else { light });
            }
        }
        self.solids.add_box(frame.lift(0.0, 0.95, z + 1.7), yaw, [half_width + 0.05, 0.07], 0.06, dark);
        for side in [-1.0, 1.0] {
            self.solids.add_box(frame.lift(side * half_width, 0.95, z), yaw, [0.07, 0.07], 1.84, dark);
            self.solids.add_box(frame.lift(side * half_width, -0.75, z), yaw, [0.05, 0.05], 1.84, dark);
        }
        let notice = if seed * 9.0 % 1.0 < 0.5 { matte(206.0, 200.0, 184.0) } else { matte(214.0, 196.0, 92.0) };
        let center = frame.at(half_width * (seed - 0.5), 1.0);
        self.solids.panel(Panel { center, yaw: yaw + PI, half_width: 0.2, bottom: z + 0.95, top: z + 1.45, depth: 0.02 }, notice);
    }
}
