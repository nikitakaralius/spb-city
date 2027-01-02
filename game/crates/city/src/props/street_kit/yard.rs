//! Предметы дворов: клумба из шин, лебедь, бельё, гаражи, голубятня, кольцо.

use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::{FLOWERS, StreetKit};
use crate::props::coat::{Coat, FINE, Vertex, fine, matte};
use crate::props::shapes::{Frame, Panel, Shapes, lift, turn};

const TURNS: [f64; 2] = [0.0, PI];

impl StreetKit<'_> {
    pub(super) fn tyre_bed(&mut self, frame: &Frame, z: f64, seed: f64) {
        const TYRES: [Coat; 5] = [
            matte(232.0, 196.0, 60.0),
            matte(70.0, 140.0, 190.0),
            matte(220.0, 92.0, 70.0),
            matte(90.0, 160.0, 96.0),
            matte(236.0, 232.0, 224.0),
        ];
        let [x, y] = frame.center();
        for i in 0..9_u8 {
            let angle = turn(f64::from(i), 9.0);
            let coat = TYRES[(usize::from(i) + (seed * 5.0) as usize) % if seed < 0.5 { 2 } else { 5 }];
            self.half_tyre(Frame::new([x + cos(angle) * 1.25, y + sin(angle) * 1.25], angle + PI / 2.0), z, coat);
        }
        self.solids.cylinder([x, y, z], [1.15, 1.0], 0.14, 9, matte(66.0, 52.0, 40.0));
        for i in 0..7_u8 {
            let step = f64::from(i);
            let angle = step * 2.4;
            let radius = 0.25 + 0.1 * step;
            let at = [x + cos(angle) * radius, y + sin(angle) * radius];
            let flower = FLOWERS[(usize::from(i) + (seed * 9.0) as usize) % 5].with_material(FINE);
            self.solids.foliage(lift(at, z + 0.1), 0.2, 0.36, 5, seed + step, fine(58.0, 92.0, 44.0));
            self.solids.foliage(lift(at, z + 0.44), 0.09, 0.12, 4, seed * 3.0 + step, flower);
        }
        for i in 0..3 {
            let step = f64::from(i);
            let angle = step * 2.09 + seed * 5.0;
            let roll = (seed * 7.0 + step * 0.31) % 1.0;
            self.spots.vases.push([x + cos(angle) * 0.5, -(y + sin(angle) * 0.5), z + 0.12, 0.45, roll]);
        }
    }

    /// Вкопанная до половины шина.
    fn half_tyre(&mut self, frame: Frame, z: f64, coat: Coat) {
        const SEGMENTS: f64 = 7.0;
        let mut previous: Option<[[f64; 3]; 4]> = None;
        for i in 0..=SEGMENTS as u32 {
            let angle = f64::from(i) / SEGMENTS * PI;
            let (c, s) = (cos(angle), sin(angle));
            let section = [[0.34, -0.11], [0.34, 0.11], [0.2, 0.11], [0.2, -0.11]]
                .map(|[radius, across]| frame.lift(c * radius, across, z + s * radius - 0.02));
            if let Some(previous) = previous {
                let faces = [
                    ([0, 1], [c * frame.cos, s, -c * frame.sin]),
                    ([1, 2], [-frame.sin, 0.1, -frame.cos]),
                    ([3, 0], [frame.sin, 0.1, frame.cos]),
                ];
                for ([a, b], normal) in faces {
                    let corner = |[x, y, z]: [f64; 3]| Vertex::new([x, y], z, normal, coat);
                    self.solids.face([previous[a], previous[b], section[b], section[a]].map(corner));
                    self.solids.face([section[a], section[b], previous[b], previous[a]].map(corner));
                }
            }
            previous = Some(section);
        }
    }

    pub(super) fn swan(&mut self, frame: &Frame, z: f64, seed: f64) {
        const NECK: [[f64; 2]; 6] = [[0.4, 0.2], [0.62, 0.42], [0.62, 0.72], [0.48, 0.98], [0.52, 1.18], [0.7, 1.2]];
        let center = frame.center();
        let plumage = if seed < 0.75 { matte(238.0, 238.0, 234.0) } else { matte(52.0, 54.0, 58.0) };
        self.solids.tube(lift(center, z), [0.42, 0.5], 0.22, 10, plumage);
        self.solids.cylinder(lift(center, z + 0.22), [0.5, 0.36], 0.1, 10, plumage);
        for side in [-1.0, 1.0] {
            for i in 0..4 {
                let i = f64::from(i);
                let root = frame.lift(0.1 - 0.16 * i, side * (0.4 + 0.02 * i), z + 0.2);
                let tip = frame.lift(-0.3 - 0.17 * i, side * (0.52 + 0.05 * i), z + 0.52 + 0.05 * i);
                self.solids.bar(root, tip, 0.055, plumage);
            }
        }
        for i in 0..5 {
            let [from, to] = [NECK[i], NECK[i + 1]].map(|[along, height]| frame.lift(along, 0.0, z + height));
            self.solids.bar(from, to, if i < 4 { 0.055 } else { 0.075 }, plumage);
        }
        self.solids.bar(frame.lift(0.7, 0.0, z + 1.19), frame.lift(0.9, 0.0, z + 1.12), 0.03, matte(210.0, 70.0, 40.0));
        self.solids.foliage(lift(center, z + 0.25), 0.3, 0.38, 6, seed, fine(78.0, 118.0, 58.0));
        let flower = FLOWERS[(seed * 17.0 % 5.0) as usize].with_material(FINE);
        self.solids.foliage(lift(center, z + 0.52), 0.2, 0.2, 5, seed + 3.0, flower);
    }

    /// Перекладина для выбивания ковров, иногда с ковром.
    pub(super) fn rug_beater(&mut self, frame: &Frame, z: f64, seed: f64) {
        let metal = if seed < 0.5 { matte(70.0, 110.0, 130.0) } else { matte(150.0, 150.0, 140.0) };
        for post in [-1.15, 1.15] {
            self.solids.bar(frame.lift(post, 0.0, z), frame.lift(post, 0.0, z + 1.75), 0.035, metal);
            self.solids.bar(frame.lift(post, -0.45, z), frame.lift(post, 0.0, z + 0.9), 0.025, metal);
        }
        for height in [1.75, 1.35] {
            self.solids.bar(frame.lift(-1.15, 0.0, z + height), frame.lift(1.15, 0.0, z + height), 0.03, metal);
        }
        if seed * 7.0 % 1.0 >= 0.55 {
            return;
        }
        let rug = if seed * 13.0 % 1.0 < 0.5 { fine(118.0, 30.0, 34.0) } else { fine(84.0, 38.0, 60.0) };
        for side in [-1.0, 1.0] {
            let layers = [
                (0.75, [0.5, 1.79], 0.01, rug),
                (0.6, [0.68, 1.7], 0.03, fine(214.0, 178.0, 120.0)),
                (0.48, [0.78, 1.62], 0.05, rug),
                (0.2, [1.0, 1.42], 0.07, fine(40.0, 60.0, 96.0)),
            ];
            for (half_width, [bottom, top], depth, coat) in layers {
                let yaw = frame.yaw + if side > 0.0 { PI } else { 0.0 };
                let center = frame.at(0.05, side * 0.05);
                self.solids.panel(Panel { center, yaw, half_width, bottom: z + bottom + 0.18 * side, top: z + top, depth }, coat);
            }
        }
    }

    pub(super) fn laundry(&mut self, frame: &Frame, z: f64, seed: f64) {
        const POLE: Coat = matte(96.0, 110.0, 112.0);
        const CLOTH: [Coat; 6] = [
            fine(240.0, 240.0, 236.0),
            fine(150.0, 190.0, 220.0),
            fine(236.0, 200.0, 110.0),
            fine(214.0, 120.0, 130.0),
            fine(120.0, 160.0, 130.0),
            fine(70.0, 84.0, 120.0),
        ];
        for end in [-2.6, 2.6] {
            self.solids.bar(frame.lift(end, 0.0, z), frame.lift(end, 0.0, z + 2.05), 0.04, POLE);
            self.solids.bar(frame.lift(end, -0.7, z + 2.0), frame.lift(end, 0.7, z + 2.0), 0.03, POLE);
        }
        for line in [-0.6, 0.0, 0.6] {
            self.solids.bar(frame.lift(-2.6, line, z + 2.0), frame.lift(2.6, line, z + 1.98), 0.006, matte(200.0, 200.0, 196.0));
        }
        for line in [-0.6, 0.6] {
            let mut along = -2.2;
            for i in 0..7_u8 {
                if along >= 1.9 {
                    break;
                }
                let step = f64::from(i);
                let roll = seed * (step * 3.0 + 5.0 + line) * 11.0 % 1.0;
                let half_width = 0.28 + roll * 0.42;
                let length = if roll < 0.3 {
                    0.55
                } else if roll < 0.6 {
                    0.8
                } else {
                    1.25
                };
                let sway = line + 0.03 * sin(step * 2.0);
                let spot = frame.at(along + half_width, sway);
                let coat = CLOTH[(usize::from(i) * 5 + (seed * 31.0) as usize + if line > 0.0 { 2 } else { 0 }) % 6];
                let mut hang = |center: [f64; 2], half_width: f64, [bottom, top]: [f64; 2]| {
                    for turn in TURNS {
                        let yaw = frame.yaw + turn;
                        self.solids.panel(Panel { center, yaw, half_width, bottom: z + bottom, top: z + top, depth: 0.008 }, coat);
                    }
                };
                if length >= 1.0 || half_width >= 0.42 {
                    hang(spot, half_width, [2.0 - length, 1.99]);
                } else if roll < 0.3 {
                    // футболка
                    hang(spot, 0.26, [1.36, 1.99]);
                    hang(spot, 0.42, [1.72, 1.95]);
                } else {
                    // штаны
                    hang(spot, 0.24, [1.62, 1.99]);
                    for leg in [-0.13, 0.13] {
                        hang(frame.at(along + half_width + leg, sway), 0.1, [0.98, 1.66]);
                    }
                }
                along += half_width * 2.0 + 0.12 + roll * 0.3;
            }
        }
    }

    pub(super) fn domino_table(&mut self, frame: &Frame, z: f64, seed: f64) {
        const WOOD: Coat = matte(136.0, 100.0, 66.0);
        const METAL: Coat = matte(84.0, 92.0, 88.0);
        let yaw = frame.yaw;
        let top = if seed < 0.5 { matte(60.0, 96.0, 120.0) } else { WOOD };
        self.solids.block(lift(frame.center(), z + 0.7), yaw, [0.95, 0.36], 0.05, top);
        for leg in [-0.7, 0.7] {
            self.solids.block(frame.lift(leg, 0.0, z), yaw, [0.05, 0.26], 0.7, METAL);
        }
        for bench in [-0.75, 0.75] {
            self.solids.block(frame.lift(0.0, bench, z + 0.42), yaw, [0.95, 0.15], 0.05, WOOD);
            for leg in [-0.7, 0.7] {
                self.solids.block(frame.lift(leg, bench, z), yaw, [0.05, 0.12], 0.42, METAL);
            }
        }
        self.solids.add_details(|mesh| {
            for i in 0..7 {
                let step = f64::from(i);
                let tile = frame.lift(-0.4 + step * 0.13, 0.05 * sin(step * 2.0 + seed * 9.0), z + 0.75);
                mesh.block(tile, yaw + f64::from(i % 3) * 0.8, [0.045, 0.02], 0.012, fine(240.0, 238.0, 228.0));
            }
        });
    }

    /// Ряд гаражей-ракушек.
    pub(super) fn garages(&mut self, frame: &Frame, z: f64, seed: f64, count: u32) {
        const COATS: [Coat; 5] = [
            matte(92.0, 112.0, 98.0),
            matte(122.0, 92.0, 74.0),
            matte(86.0, 104.0, 122.0),
            matte(148.0, 146.0, 138.0),
            matte(108.0, 74.0, 60.0),
        ];
        let yaw = frame.yaw;
        for i in 0..count {
            let along = (f64::from(i) - (f64::from(count) - 1.0) / 2.0) * 3.15;
            let roll = seed * f64::from(i + 3) * 13.0 % 1.0;
            let coat = COATS[(roll * 5.0) as usize];
            let dark = coat.shaded(0.7);
            let height = 2.15 + roll * 0.2;
            let front = |offset: f64, half_width: f64, [bottom, top]: [f64; 2], depth: f64| Panel {
                center: frame.at(along + offset, -2.9),
                yaw,
                half_width,
                bottom: z + bottom,
                top: z + top,
                depth,
            };
            let door =
                |offset: f64, half_width: f64, depth: f64| Panel { top: z + height - 0.14, ..front(offset, half_width, [0.1, 0.0], depth) };
            self.solids.block(frame.lift(along, 0.0, z), yaw, [1.5, 2.9], height, coat);
            self.solids.block(frame.lift(along, 0.0, z + height), yaw, [1.56, 3.0], 0.08, dark);
            for leaf in [-0.7, 0.7] {
                self.solids.panel(door(leaf, 0.66, 0.03), coat.brightened(1.18));
                self.solids.add_details(|mesh| {
                    for rib in [0.5, 1.5] {
                        mesh.panel(Panel { top: z + rib + 0.05, ..front(leaf, 0.62, [rib, 0.0], 0.045) }, dark);
                    }
                });
            }
            self.solids.panel(door(0.0, 0.012, 0.05), matte(30.0, 32.0, 32.0));
            self.solids.panel(front(0.16, 0.07, [1.02, 1.14], 0.06), matte(60.0, 60.0, 58.0));
            self.solids.add_details(|mesh| {
                mesh.panel(front(-0.5, 0.1, [1.55, 1.78], 0.05), matte(232.0, 230.0, 222.0));
                let rust = Panel { top: z + 0.24 + roll * 0.3, ..front(roll - 0.5, 0.3, [0.02, 0.0], 0.036) };
                mesh.panel(rust, matte(128.0, 72.0, 42.0));
            });
        }
    }

    pub(super) fn transformer_booth(&mut self, frame: &Frame, z: f64, seed: f64) {
        const LOUVER: Coat = matte(60.0, 64.0, 62.0);
        let (center, yaw) = (frame.center(), frame.yaw);
        let wall = if seed < 0.4 {
            matte(172.0, 120.0, 92.0)
        } else if seed < 0.7 {
            matte(206.0, 196.0, 170.0)
        } else {
            matte(196.0, 190.0, 186.0)
        };
        self.solids.block(lift(center, z), yaw, [2.6, 2.0], 0.4, matte(120.0, 118.0, 114.0));
        self.solids.block(lift(center, z + 0.4), yaw, [2.5, 1.9], 2.9, wall);
        self.solids.block(lift(center, z + 3.3), yaw, [2.75, 2.15], 0.16, matte(104.0, 104.0, 100.0));
        for door in [-1.1, 1.1] {
            let leaf = Panel { center: frame.at(door, -1.9), yaw, half_width: 0.72, bottom: z + 0.42, top: z + 2.5, depth: 0.02 };
            self.solids.panel(leaf, LOUVER);
            let inner = Panel { half_width: 0.67, bottom: z + 0.46, top: z + 2.45, depth: 0.035, ..leaf };
            self.solids.panel(inner, matte(104.0, 116.0, 112.0));
            self.solids.panel(Panel { half_width: 0.012, depth: 0.05, ..inner }, matte(40.0, 44.0, 42.0));
            let warning = [[-0.17, 1.55], [0.17, 1.55], [0.0, 1.86]].map(|[along, height]| {
                let normal = [frame.sin, 0.0, frame.cos];
                self.solids.put(Vertex::new(frame.at(door + along, -1.96), z + height, normal, matte(236.0, 196.0, 40.0)))
            });
            self.solids.triangle(warning);
            self.solids.add_details(|mesh| {
                for i in 0..5 {
                    let step = f64::from(i) * 0.07;
                    mesh.panel(Panel { half_width: 0.4, bottom: z + 0.75 + step, top: z + 0.785 + step, depth: 0.045, ..leaf }, LOUVER);
                }
            });
        }
        for side in [-1.0, 1.0] {
            let vent = Panel {
                center: frame.at(side * 2.5, 0.2),
                yaw: yaw + side * PI / 2.0,
                half_width: 0.5,
                bottom: z + 2.3,
                top: z + 2.8,
                depth: 0.02,
            };
            self.solids.panel(vent, matte(50.0, 54.0, 54.0));
        }
    }

    pub(super) fn dovecote(&mut self, frame: &Frame, z: f64, seed: f64) {
        const WHITE: Coat = matte(232.0, 230.0, 222.0);
        const LADDER: Coat = matte(120.0, 104.0, 84.0);
        let (center, yaw) = (frame.center(), frame.yaw);
        let house = if seed < 0.5 { matte(78.0, 122.0, 146.0) } else { matte(112.0, 140.0, 92.0) };
        for [along, across] in [[-1.0, -0.8], [1.0, -0.8], [-1.0, 0.8], [1.0, 0.8]] {
            self.solids.bar(frame.lift(along, across, z), frame.lift(along, across, z + 1.9), 0.07, matte(92.0, 80.0, 66.0));
        }
        self.solids.block(lift(center, z + 1.9), yaw, [1.25, 1.05], 0.12, matte(112.0, 96.0, 76.0));
        self.solids.block(lift(center, z + 2.02), yaw, [1.15, 0.95], 1.7, house);
        self.solids.block(lift(center, z + 3.72), yaw, [1.4, 1.2], 0.1, matte(96.0, 92.0, 88.0));
        let front = Panel { center: frame.at(0.0, -0.95), yaw, half_width: 0.95, bottom: z + 2.7, top: z + 3.55, depth: 0.02 };
        self.solids.panel(front, matte(38.0, 42.0, 44.0));
        for k in -3..=3 {
            let center = frame.at(f64::from(k) * 0.28, -0.95);
            self.solids.panel(Panel { center, half_width: 0.015, depth: 0.035, ..front }, WHITE);
        }
        self.solids.panel(Panel { half_width: 0.98, bottom: z + 2.62, top: z + 2.7, depth: 0.04, ..front }, WHITE);
        self.solids.bar(frame.lift(-1.1, -1.35, z + 2.5), frame.lift(1.1, -1.35, z + 2.5), 0.03, WHITE);
        for rail in [-0.3, 0.3] {
            self.solids.bar(frame.lift(1.35 + 0.5, rail, z), frame.lift(1.3, rail, z + 2.0), 0.03, LADDER);
        }
        self.solids.add_details(|mesh| {
            for i in 1..6 {
                let i = f64::from(i);
                let [from, to] = [-0.3, 0.3].map(|across| frame.lift(1.85 - 0.09 * i, across, z + i * 0.33));
                mesh.bar(from, to, 0.022, LADDER);
            }
        });
        for i in 0..4 {
            let along = -0.9 + f64::from(i) * 0.55 + seed * 0.2;
            let dove = if i % 2 == 1 { WHITE } else { matte(140.0, 146.0, 156.0) };
            self.solids.block(frame.lift(along, -1.35, z + 2.53), yaw + PI / 2.0, [0.12, 0.05], 0.1, dove);
            self.solids.block(frame.lift(along, -1.45, z + 2.6), yaw, [0.035, 0.035], 0.08, dove);
        }
    }

    pub(super) fn basketball_hoop(&mut self, frame: &Frame, z: f64) {
        const METAL: Coat = matte(86.0, 92.0, 96.0);
        const RED: Coat = matte(190.0, 50.0, 40.0);
        self.solids.bar(frame.lift(0.0, 0.0, z), frame.lift(0.0, 0.0, z + 3.1), 0.06, METAL);
        self.solids.bar(frame.lift(0.0, 0.0, z + 3.05), frame.lift(0.0, -0.8, z + 3.25), 0.045, METAL);
        let board = Panel { center: frame.at(0.0, -0.82), yaw: frame.yaw, half_width: 0.85, bottom: z + 2.85, top: z + 3.9, depth: 0.02 };
        for turn in TURNS {
            self.solids.panel(Panel { yaw: frame.yaw + turn, ..board }, matte(232.0, 230.0, 224.0));
        }
        let line = Panel { half_width: 0.3, depth: 0.03, ..board };
        self.solids.panel(Panel { bottom: z + 3.0, top: z + 3.05, ..line }, RED);
        self.solids.panel(Panel { bottom: z + 3.4, top: z + 3.45, ..line }, RED);
        for side in [-0.29, 0.29] {
            let center = frame.at(side, -0.82);
            self.solids.panel(Panel { center, half_width: 0.025, bottom: z + 3.0, top: z + 3.45, ..line }, RED);
        }
        let [x, y] = frame.at(0.0, -1.12);
        for i in 0..9 {
            let [from, to] = [i, i + 1].map(|k| {
                let angle = turn(f64::from(k), 9.0);
                [x + cos(angle) * 0.23, y + sin(angle) * 0.23, z + 3.02]
            });
            self.solids.bar(from, to, 0.014, matte(214.0, 90.0, 40.0));
        }
    }
}
