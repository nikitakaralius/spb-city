//! Велостойка, киоск, часы, цепи, щит, почтовый ящик, дорожные работы, вентиляция метро.

use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::cafe::UMBRELLAS;
use super::{IRON, StreetKit};
use crate::props::mesh::{Coat, DetailedMesh, GLOWING, Mesh, Vertex, fine, matte};
use crate::props::shapes::{Frame, Panel, Shapes, lift, turn};

const TURNS: [f64; 2] = [0.0, PI];

impl<Solid: DetailedMesh, Ground: Mesh> StreetKit<'_, Solid, Ground> {
    pub(super) fn bike_rack(&mut self, frame: &Frame, z: f64, seed: f64) {
        const RACK: Coat = matte(150.0, 156.0, 158.0);
        let count = 3 + (seed * 3.0) as u32;
        for i in 0..count {
            let along = (f64::from(i) - f64::from(count - 1) / 2.0) * 0.8;
            let roll = seed * f64::from(i + 2) * 11.0 % 1.0;
            let [near, far] = [-0.32, 0.32].map(|across| frame.at(along, across));
            self.solids.bar(lift(near, z), lift(near, z + 0.8), 0.024, RACK);
            self.solids.bar(lift(far, z), lift(far, z + 0.8), 0.024, RACK);
            self.solids.bar(lift(near, z + 0.8), lift(far, z + 0.8), 0.024, RACK);
            if roll >= 0.22 {
                self.bike(Frame::new(frame.at(along + 0.13, 0.0), frame.yaw + PI / 2.0 + 0.18 * (roll - 0.5)), z, roll);
            }
        }
    }

    fn bike(&mut self, frame: Frame, z: f64, roll: f64) {
        const DARK: Coat = fine(30.0, 30.0, 32.0);
        const WHEEL: f64 = 0.34;
        let coat = [
            fine(190.0, 40.0, 44.0),
            fine(36.0, 92.0, 150.0),
            fine(230.0, 226.0, 218.0),
            fine(40.0, 44.0, 46.0),
            fine(60.0, 140.0, 110.0),
            fine(226.0, 140.0, 40.0),
        ][(roll * 47.0 % 6.0) as usize];
        let rear = frame.lift(-0.52, 0.0, z + WHEEL);
        let front = frame.lift(0.52, 0.0, z + WHEEL);
        let crank = frame.lift(-0.06, 0.0, z + 0.3);
        for hub in [rear, front] {
            self.solids.ring(hub, frame.yaw, WHEEL, 0.045, 10, fine(24.0, 24.0, 26.0));
            self.solids.add_details(|mesh| mesh.ring(hub, frame.yaw, 0.05, 0.05, 6, fine(170.0, 172.0, 174.0)));
        }
        let saddle = frame.lift(-0.17, 0.0, z + 0.76);
        self.solids.bar(rear, crank, 0.016, coat);
        self.solids.bar(crank, frame.lift(-0.2, 0.0, z + 0.86), 0.02, coat);
        self.solids.bar(rear, saddle, 0.013, coat);
        self.solids.bar(saddle, frame.lift(0.38, 0.0, z + 0.78), 0.02, coat);
        self.solids.bar(crank, frame.lift(0.4, 0.0, z + 0.68), 0.021, coat);
        self.solids.bar(front, frame.lift(0.36, 0.0, z + 0.92), 0.018, coat);
        self.solids.add_box(frame.lift(-0.21, 0.0, z + 0.86), frame.yaw, [0.13, 0.06], 0.05, DARK);
        self.solids.bar(frame.lift(0.34, -0.26, z + 0.98), frame.lift(0.34, 0.26, z + 0.98), 0.014, DARK);
        if roll > 0.7 {
            self.solids.add_box(frame.lift(0.62, 0.0, z + 0.72), frame.yaw, [0.14, 0.17], 0.2, fine(142.0, 108.0, 70.0));
        }
    }

    /// Киоск с полосатым навесом и афишами по бокам.
    pub(super) fn kiosk(&mut self, frame: &Frame, z: f64, seed: f64) {
        let (center, yaw) = (frame.center(), frame.yaw);
        let wall = [matte(52.0, 92.0, 84.0), matte(112.0, 40.0, 44.0), matte(226.0, 214.0, 190.0), matte(44.0, 62.0, 92.0)]
            [(seed * 4.0) as usize];
        self.solids.add_box(lift(center, z), yaw, [1.15, 0.85], 2.5, wall);
        self.solids.add_box(lift(center, z + 2.5), yaw, [1.3, 1.0], 0.14, matte(44.0, 48.0, 50.0));
        self.solids.cylinder(lift(center, z + 2.64), [0.9, 0.3], 0.32, 8, matte(60.0, 66.0, 66.0));
        let window = Panel { center: frame.at(0.0, -0.85), yaw, half_width: 0.86, bottom: z + 1.05, top: z + 2.05, depth: 0.02 };
        self.solids.panel(window, matte(255.0, 206.0, 132.0).with_material(GLOWING));
        for side in [-0.3, 0.3] {
            self.solids.add_box(frame.lift(side, -0.88, z + 1.05), yaw, [0.018, 0.02], 1.0, matte(40.0, 44.0, 46.0));
        }
        self.solids.add_box(frame.lift(0.0, -1.02, z + 0.98), yaw, [0.95, 0.2], 0.05, matte(210.0, 204.0, 192.0));
        self.awning(frame, z, UMBRELLAS[(seed * 8.0) as usize % 4]);
        for side in [1.0, -1.0] {
            let center = frame.at(side * 1.15, 0.0);
            let yaw = yaw + side * PI / 2.0;
            self.solids.panel(Panel { center, yaw, half_width: 0.55, bottom: z + 0.6, top: z + 2.1, depth: 0.03 }, Coat::poster(seed));
        }
        self.solids.add_details(|mesh| {
            for i in 0..4_u8 {
                let cup = if i % 2 == 0 { matte(240.0, 236.0, 226.0) } else { matte(150.0, 96.0, 54.0) };
                mesh.cylinder(frame.lift(-0.6 + f64::from(i) * 0.18, -1.04, z + 1.03), [0.05, 0.04], 0.13, 6, cup);
            }
        });
        self.solids.tube(frame.lift(0.98, -1.25, z), [0.17, 0.2], 0.62, 7, matte(70.0, 74.0, 74.0));
    }

    fn awning(&mut self, frame: &Frame, z: f64, [odd, even]: [Coat; 2]) {
        for i in 0..8 {
            let along = -1.12 + f64::from(i) * 0.28;
            let coat = if i % 2 == 1 { odd } else { even };
            let corner = |along: f64, across: f64, height: f64| Vertex::new(frame.at(along, across), height, [0.0, 0.9, 0.3], coat);
            self.solids.add_face([
                corner(along, -1.62, z + 2.08),
                corner(along + 0.28, -1.62, z + 2.08),
                corner(along + 0.28, -0.85, z + 2.42),
                corner(along, -0.85, z + 2.42),
            ]);
            self.solids.add_face([
                corner(along, -1.62, z + 1.93),
                corner(along + 0.28, -1.62, z + 1.93),
                corner(along + 0.28, -1.62, z + 2.08),
                corner(along, -1.62, z + 2.08),
            ]);
        }
    }

    /// Уличные часы на столбе с двумя циферблатами.
    pub(super) fn clock(&mut self, frame: &Frame, z: f64) {
        const HAND: Coat = matte(24.0, 24.0, 26.0);
        let (center, [x, y]) = (frame.center(), frame.center());
        self.solids.tube(lift(center, z), [0.2, 0.14], 0.5, 8, IRON);
        self.solids.tube(lift(center, z + 0.5), [0.075, 0.055], 2.7, 8, IRON);
        self.solids.cylinder(lift(center, z + 3.15), [0.12, 0.12], 0.08, 8, IRON);
        self.solids.cylinder(lift(center, z + 4.15), [0.12, 0.02], 0.3, 8, IRON);
        for side in TURNS {
            let yaw = frame.yaw + side;
            self.solids.disc(lift(center, z + 3.7), yaw, 0.5, 0.1, 18, IRON);
            let (c, s) = (cos(yaw), sin(yaw));
            let face = [x + s * 0.115, y - c * 0.115];
            let dial = |radius: f64, angle: f64, depth: f64| {
                [
                    face[0] + c * sin(angle) * radius + s * depth,
                    face[1] + s * sin(angle) * radius - c * depth,
                    z + 3.7 + cos(angle) * radius,
                ]
            };
            let rim: Vec<u32> = (0..18)
                .map(|k| {
                    let [x, y, z] = dial(0.44, turn(f64::from(k), 18.0), 0.0);
                    self.solids.add_vertex(Vertex::new([x, y], z, [s, 0.0, c], matte(236.0, 226.0, 196.0).with_material(GLOWING)))
                })
                .collect();
            for k in 1..17 {
                self.solids.add_triangle([rim[0], rim[k], rim[k + 1]]);
            }
            self.solids.add_details(|mesh| {
                for k in 0..12 {
                    let angle = turn(f64::from(k), 12.0);
                    let inner = if k % 3 == 0 { 0.34 } else { 0.38 };
                    mesh.bar(dial(inner, angle, 0.012), dial(0.41, angle, 0.012), 0.011, matte(30.0, 30.0, 32.0));
                }
            });
            self.solids.bar(dial(-0.05, -1.05, 0.02), dial(0.24, -1.05, 0.02), 0.018, HAND);
            self.solids.bar(dial(-0.07, 1.1, 0.03), dial(0.37, 1.1, 0.03), 0.013, HAND);
        }
        self.solids.add_box(lift(center, z + 3.22), frame.yaw, [0.1, 0.09], 0.96, IRON);
    }

    /// Тумбы с провисающими цепями.
    pub(super) fn chain_posts(&mut self, frame: &Frame, z: f64, posts: u32) {
        const SPACING: f64 = 1.75;
        let middle = (f64::from(posts) - 1.0) / 2.0;
        for i in 0..posts {
            let step = f64::from(i);
            let post = frame.at((step - middle) * SPACING, 0.0);
            self.solids.tube(lift(post, z), [0.13, 0.11], 0.12, 7, IRON);
            self.solids.tube(lift(post, z + 0.12), [0.075, 0.055], 0.66, 7, IRON);
            self.solids.cylinder(lift(post, z + 0.78), [0.1, 0.04], 0.16, 7, IRON);
            self.solids.add_details(|mesh| mesh.cylinder(lift(post, z + 0.75), [0.1, 0.1], 0.05, 7, IRON));
            if i == 0 {
                continue;
            }
            let previous = (step - 1.0 - middle) * SPACING;
            let link = |k: u32| {
                let t = f64::from(k) / 5.0;
                let swing = 2.0 * t - 1.0;
                frame.lift(previous + t * SPACING, 0.0, z + 0.72 - 0.26 * (1.0 - swing * swing))
            };
            self.solids.add_details(|mesh| {
                for k in 0..5 {
                    mesh.bar(link(k), link(k + 1), 0.017, matte(56.0, 60.0, 60.0));
                }
            });
        }
    }

    /// Складной рекламный щит.
    pub(super) fn sandwich_board(&mut self, frame: &Frame, z: f64, seed: f64) {
        let [x, y] = frame.center();
        for side in TURNS {
            let (c, s) = (cos(frame.yaw + side), sin(frame.yaw + side));
            let corner = |across: f64, up: f64, depth: f64, coat: Coat| {
                Vertex::new([x + c * across + s * depth, y + s * across - c * depth], z + up, [s * 0.95, 0.25, c * 0.95], coat)
                    .with_uv((across + 0.3) / 0.6, up / 1.05)
            };
            let poster = Coat::poster(seed);
            self.solids.add_face([
                corner(-0.33, 0.0, 0.3, IRON),
                corner(0.33, 0.0, 0.3, IRON),
                corner(0.33, 1.12, 0.02, IRON),
                corner(-0.33, 1.12, 0.02, IRON),
            ]);
            self.solids.add_face([
                corner(-0.29, 0.08, 0.3, poster),
                corner(0.29, 0.08, 0.3, poster),
                corner(0.29, 1.06, 0.055, poster),
                corner(-0.29, 1.06, 0.055, poster),
            ]);
        }
    }

    /// Синий почтовый ящик.
    pub(super) fn mailbox(&mut self, frame: &Frame, z: f64) {
        const BLUE: Coat = matte(34.0, 78.0, 160.0);
        let (center, yaw) = (frame.center(), frame.yaw);
        self.solids.add_box(lift(center, z), yaw, [0.04, 0.04], 0.7, matte(60.0, 64.0, 68.0));
        self.solids.add_box(lift(center, z + 0.7), yaw, [0.25, 0.19], 0.62, BLUE);
        self.solids.cylinder(lift(center, z + 1.32), [0.24, 0.1], 0.1, 8, BLUE);
        let slot = Panel { center, yaw, half_width: 0.16, bottom: z + 1.08, top: z + 1.14, depth: 0.2 };
        self.solids.panel(slot, matte(20.0, 24.0, 30.0));
        self.solids.panel(Panel { half_width: 0.18, bottom: z + 0.8, top: z + 0.98, ..slot }, matte(236.0, 238.0, 240.0));
    }

    /// Огороженная яма дорожных работ с конусами.
    pub(super) fn roadworks(&mut self, frame: &Frame, z: f64) {
        const WHITE: Coat = matte(236.0, 234.0, 228.0);
        const CONE: Coat = matte(226.0, 92.0, 28.0);
        let yaw = frame.yaw;
        self.barrier(frame.at(0.0, -0.95), z, yaw, 1.25, WHITE);
        self.barrier(frame.at(0.0, 0.95), z, yaw + PI, 1.25, WHITE);
        self.barrier(frame.at(1.4, 0.0), z, yaw + PI / 2.0, 0.8, WHITE);
        self.barrier(frame.at(-1.4, 0.0), z, yaw + -PI / 2.0, 0.8, WHITE);
        self.solids.tube(frame.lift(0.55, 0.15, z), [0.75, 0.05], 0.5, 9, matte(150.0, 122.0, 84.0));
        self.solids.add_box(frame.lift(-0.55, 0.0, z), yaw, [0.62, 0.5], 0.012, matte(24.0, 22.0, 20.0));
        for [along, across] in [[-1.8, -1.1], [1.85, -1.05]] {
            let cone = frame.at(along, across);
            self.solids.add_box(lift(cone, z), yaw, [0.19, 0.19], 0.04, matte(34.0, 34.0, 36.0));
            self.solids.tube(lift(cone, z + 0.04), [0.14, 0.09], 0.22, 8, CONE);
            self.solids.tube(lift(cone, z + 0.26), [0.09, 0.065], 0.13, 8, WHITE);
            self.solids.cylinder(lift(cone, z + 0.39), [0.065, 0.03], 0.2, 8, CONE);
        }
        let lamp = matte(255.0, 120.0, 30.0).with_material(GLOWING);
        self.solids.cylinder(frame.lift(-1.35, -0.95, z + 1.12), [0.07, 0.06], 0.14, 6, lamp);
    }

    fn barrier(&mut self, center: [f64; 2], z: f64, angle: f64, half_width: f64, white: Coat) {
        const RED: Coat = matte(204.0, 46.0, 36.0);
        let (c, s) = (cos(angle), sin(angle));
        for rail in [0.45, 0.85] {
            for k in 0..6 {
                let offset = (f64::from(k) - 2.5) * half_width / 3.0;
                let plank = Panel {
                    center: [center[0] + c * offset, center[1] + s * offset],
                    yaw: angle,
                    half_width: half_width / 6.0,
                    bottom: z + rail,
                    top: z + rail + 0.2,
                    depth: 0.02,
                };
                self.solids.two_sided_panel(plank, if k % 2 == 1 { RED } else { white });
            }
        }
        for end in [-1.0, 1.0] {
            let leg = [center[0] + c * half_width * end * 0.9, center[1] + s * half_width * end * 0.9];
            self.solids.add_box(lift(leg, z), angle, [0.025, 0.025], 1.1, white);
            self.solids.add_box(lift(leg, z), angle, [0.05, 0.25], 0.05, matte(50.0, 52.0, 54.0));
        }
    }

    /// Вентиляционный павильон метро.
    pub(super) fn vent_pavilion(&mut self, frame: &Frame, z: f64, seed: f64) {
        const DARK: Coat = matte(58.0, 60.0, 58.0);
        const ROOF: Coat = matte(74.0, 96.0, 86.0);
        let wall = if seed < 0.5 { matte(196.0, 176.0, 136.0) } else { matte(176.0, 170.0, 158.0) };
        let center = frame.center();
        self.solids.cylinder(lift(center, z), [1.55, 1.5], 0.5, 8, matte(128.0, 120.0, 114.0));
        self.solids.tube(lift(center, z + 0.5), [1.36, 1.36], 1.9, 8, wall);
        for i in 0..8 {
            let angle = turn(f64::from(i) + 0.5, 8.0);
            let louver = Panel {
                center: [frame.x + cos(angle) * 1.26, frame.y + sin(angle) * 1.26],
                yaw: angle + PI / 2.0,
                half_width: 0.36,
                bottom: z + 0.8,
                top: z + 2.15,
                depth: 0.03,
            };
            self.solids.panel(louver, DARK);
            self.solids.add_details(|mesh| {
                for k in 0..5 {
                    let step = f64::from(k) * 0.26;
                    mesh.panel(Panel { bottom: z + 0.86 + step, top: z + 0.97 + step, depth: 0.07, ..louver }, matte(112.0, 114.0, 108.0));
                }
            });
        }
        self.solids.cylinder(lift(center, z + 2.4), [1.6, 1.66], 0.18, 8, wall);
        self.solids.tube(lift(center, z + 2.58), [1.5, 0.9], 0.45, 8, ROOF);
        self.solids.cylinder(lift(center, z + 3.03), [0.9, 0.14], 0.35, 8, ROOF);
        self.solids.cylinder(lift(center, z + 3.38), [0.06, 0.02], 0.5, 5, DARK);
    }
}
