use std::f64::consts::PI;

use super::kit::{FigureKit, Ring, is_low_detail, with_far_box};
use crate::geometry::{MeshBuilder, Rgb};
use crate::js;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HorseOptions {
    /// На сколько радиан поднят на дыбы.
    pub rear_angle: f64,
    /// Не задано: грубый выше двенадцати метров.
    pub is_low_detail: Option<bool>,
    pub is_walking: bool,
    pub has_saddle: bool,
    pub without_bridle: bool,
    /// Куда тянутся поводья.
    pub reins: Option<[f64; 3]>,
}

/// Конь головой вдоль оси x.
pub fn add_horse(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, material: f64, color: Rgb, options: HorseOptions) {
    let is_low = is_low_detail(options.is_low_detail, y);
    let horse = Horse { options, cos: js::cos(options.rear_angle), sin: js::sin(options.rear_angle) };
    with_far_box(builder, |builder| {
        builder.placed(x, z, 0.0, |builder| horse.build(&mut FigureKit { builder, base_y: y, scale, material, color, is_low }));
    });
}

struct Horse {
    options: HorseOptions,
    cos: f64,
    sin: f64,
}

impl Horse {
    /// Поворачивает сечение вокруг крупа вместе с поднятым телом.
    fn tilt(&self) -> impl Fn(Ring) -> Ring + Copy + use<> {
        let (cos, sin) = (self.cos, self.sin);
        move |[x, y, z, rx, rz]| [(x + 0.75) * cos - (y - 1.15) * sin - 0.75, 1.15 + (x + 0.75) * sin + (y - 1.15) * cos, z, rx, rz]
    }

    fn build(&self, kit: &mut FigureKit) {
        let tilt = self.tilt();
        kit.tube(
            &[
                [-1.03, 1.47, 0.0, 0.13, 0.11],
                [-0.92, 1.47, 0.0, 0.28, 0.23],
                [-0.72, 1.45, 0.0, 0.355, 0.3],
                [-0.44, 1.385, 0.0, 0.325, 0.3],
                [-0.1, 1.3, 0.0, 0.335, 0.325],
                [0.24, 1.285, 0.0, 0.385, 0.325],
                [0.5, 1.345, 0.0, 0.385, 0.285],
                [0.72, 1.44, 0.0, 0.3, 0.215],
                [0.88, 1.55, 0.0, 0.17, 0.13],
            ]
            .map(tilt),
            16,
            3,
        );
        kit.tube(
            &[
                [0.58, 1.5, 0.0, 0.35, 0.175],
                [0.8, 1.72, 0.0, 0.285, 0.14],
                [0.98, 1.95, 0.0, 0.215, 0.108],
                [1.1, 2.12, 0.0, 0.165, 0.088],
                [1.17, 2.23, 0.0, 0.11, 0.07],
            ]
            .map(tilt),
            13,
            3,
        );
        kit.tube(
            &[
                [1.08, 2.24, 0.0, 0.085, 0.06],
                [1.18, 2.2, 0.0, 0.17, 0.096],
                [1.3, 2.07, 0.0, 0.176, 0.104],
                [1.42, 1.91, 0.0, 0.122, 0.078],
                [1.52, 1.77, 0.0, 0.092, 0.066],
                [1.6, 1.66, 0.0, 0.09, 0.07],
                [1.645, 1.59, 0.0, 0.05, 0.045],
            ]
            .map(tilt),
            12,
            2,
        );
        for side in [1.0, -1.0] {
            self.add_muscle(kit, [-0.72, 1.42, side * 0.17], [0.27, 0.29, 0.165]);
            self.add_muscle(kit, [0.5, 1.36, side * 0.165], [0.22, 0.31, 0.145]);
            self.add_muscle(kit, [0.78, 1.36, side * 0.085], [0.1, 0.17, 0.1]);
            if !kit.is_low {
                self.add_muscle(kit, [1.27, 2.05, side * 0.05], [0.1, 0.1, 0.062]);
                let [x, y, z, ..] = tilt([1.32, 2.115, side * 0.092, 0.0, 0.0]);
                kit.ball([x, y, z], [0.026, 0.022, 0.018], 6);
                let [x, y, z, ..] = tilt([1.62, 1.665, side * 0.05, 0.0, 0.0]);
                kit.ball([x, y, z], [0.026, 0.02, 0.02], 6);
            }
            kit.tube(
                &[
                    [1.13, 2.27, side * 0.055, 0.042, 0.032],
                    [1.15, 2.36, side * 0.07, 0.036, 0.024],
                    [1.18, 2.45, side * 0.066, 0.006, 0.006],
                ]
                .map(tilt),
                6,
                1,
            );
        }
        self.add_mane_and_tail(kit);
        for side in [-1.0, 1.0] {
            self.add_hind_leg(kit, side);
            self.add_front_leg(kit, side);
        }
        if !kit.is_low && !self.options.without_bridle {
            self.add_bridle(kit);
        }
        if self.options.has_saddle {
            kit.cloth(
                &[
                    [-0.34, 1.36, 0.0, 0.342, 0.318],
                    [-0.33, 1.37, 0.0, 0.352, 0.33],
                    [0.1, 1.3, 0.0, 0.372, 0.342],
                    [0.11, 1.3, 0.0, 0.36, 0.33],
                ]
                .map(tilt),
                16,
                2,
                7.0,
            );
            kit.tube(
                &[
                    [-0.4, 1.78, 0.0, 0.03, 0.17],
                    [-0.25, 1.72, 0.0, 0.06, 0.2],
                    [0.0, 1.69, 0.0, 0.05, 0.18],
                    [0.12, 1.76, 0.0, 0.03, 0.12],
                ]
                .map(tilt),
                8,
                2,
            );
        }
    }

    /// Место середины и полуразмеры.
    fn add_muscle(&self, kit: &mut FigureKit, [x, y, z]: [f64; 3], [half_span, radius_y, radius_z]: [f64; 3]) {
        let rings = [-1.0, -0.6, 0.0, 0.6, 1.0].map(|k: f64| {
            let bulge = js::max(0.0004, 1.0 - k * k).sqrt();
            [x + k * half_span, y, z, bulge * radius_y, bulge * radius_z]
        });
        kit.tube(&rings.map(self.tilt()), 9, 2);
    }

    fn add_mane_and_tail(&self, kit: &mut FigureKit) {
        let tilt = self.tilt();
        let lock_count = if kit.is_low { 4 } else { 9 };
        for lock in 0..lock_count {
            let i = f64::from(lock);
            let t = i / f64::from(lock_count - 1);
            let mane_x = 0.55 + 0.6 * t;
            let mane_y = 1.83 + 0.46 * js::pow(t, 0.85);
            let drop = 0.34 + 0.1 * js::sin(i * 2.3);
            let odd = f64::from(lock & 1);
            kit.cloth(
                &[
                    [mane_x, mane_y - 0.02, 0.0, 0.05, 0.05],
                    [mane_x - 0.05, mane_y + 0.025, 0.075, 0.055, 0.045],
                    [mane_x - 0.1 - 0.03 * js::sin(i), mane_y - drop * 0.45, 0.15 - 0.03 * t, 0.06, 0.032],
                    [mane_x - 0.02 - 0.1 * odd, mane_y - drop, 0.165 - 0.04 * t, 0.028, 0.018],
                ]
                .map(tilt),
                6,
                2,
                4.0,
            );
        }
        kit.cloth(&[[1.12, 2.33, 0.0, 0.04, 0.05], [1.24, 2.29, 0.01, 0.04, 0.045], [1.34, 2.16, 0.02, 0.02, 0.03]].map(tilt), 6, 2, 3.0);
        let [root_x, ..] = tilt([-1.16, 1.6, 0.0, 0.0, 0.0]);
        let [_, root_y, ..] = tilt([-1.1, 1.55, 0.0, 0.0, 0.0]);
        let strands = [[0.0, 0.0, 1.0], [-0.08, 0.05, 0.86], [0.07, -0.05, 0.92]];
        for [shift_x, shift_z, length_scale] in strands.into_iter().take(if kit.is_low { 1 } else { 3 }) {
            kit.cloth(
                &[
                    tilt([-1.0, 1.6, 0.0, 0.06, 0.06]),
                    tilt([-1.16, 1.63, shift_z * 0.4, 0.085, 0.07]),
                    [root_x - 0.24 + shift_x, root_y - 0.2, shift_z, 0.11, 0.09],
                    [root_x - 0.3 + shift_x, 0.98 - 0.1 * length_scale, shift_z * 1.4, 0.115, 0.09],
                    [root_x - 0.2 + shift_x * 1.6, 0.75 - 0.35 * length_scale, shift_z * 1.9, 0.05, 0.045],
                ],
                9,
                3,
                6.0,
            );
        }
    }

    fn add_hind_leg(&self, kit: &mut FigureKit, side: f64) {
        let leg_z = side * 0.17;
        let [right, left] = match self.options {
            HorseOptions { rear_angle, .. } if rear_angle != 0.0 => [0.13, -0.1],
            HorseOptions { is_walking: true, .. } => [0.2, -0.2],
            _ => [0.08, -0.1],
        };
        let stride = if side > 0.0 { right } else { left };
        let (tilt, sin_rear) = (self.tilt(), self.sin);
        let hip = tilt([-0.74, 1.3, leg_z, 0.28, 0.16]);
        kit.tube(
            &[
                hip,
                [-0.6 + stride * 0.5 - sin_rear * 0.05, 1.0, leg_z * 1.08, 0.2, 0.125],
                [-0.74 + stride * 0.8, 0.76, leg_z * 1.02, 0.115, 0.08],
                [-0.9 + stride, 0.585, leg_z, 0.082, 0.06],
                [-0.875 + stride, 0.46, leg_z, 0.056, 0.044],
                [-0.85 + stride, 0.28, leg_z, 0.048, 0.042],
                [-0.82 + stride, 0.15, leg_z, 0.06, 0.054],
                [-0.79 + stride, 0.09, leg_z, 0.05, 0.048],
            ],
            10,
            2,
        );
        add_hoof(kit, -0.785 + stride, leg_z);
    }

    fn add_front_leg(&self, kit: &mut FigureKit, side: f64) {
        let leg_z = side * 0.17;
        if self.options.rear_angle > 0.15 {
            let [x, y, ..] = self.tilt()([0.6, 1.32, leg_z, 0.0, 0.0]);
            add_raised_leg(kit, [x, y, leg_z], if side > 0.0 { 0.14 } else { -0.06 });
        } else if self.options.is_walking && side > 0.0 {
            add_raised_leg(kit, [0.56, 1.24, leg_z], 0.02);
        } else {
            let lean = if self.options.is_walking { -0.12 } else { 0.0 };
            kit.tube(
                &[
                    [0.6, 1.32, leg_z, 0.2, 0.125],
                    [0.6 + lean * 0.2, 1.06, leg_z, 0.14, 0.105],
                    [0.61 + lean * 0.5, 0.78, leg_z, 0.088, 0.075],
                    [0.63 + lean * 0.7, 0.62, leg_z, 0.075, 0.068],
                    [0.625 + lean * 0.85, 0.5, leg_z, 0.052, 0.045],
                    [0.62 + lean, 0.28, leg_z, 0.046, 0.042],
                    [0.63 + lean, 0.15, leg_z, 0.058, 0.053],
                    [0.645 + lean, 0.09, leg_z, 0.048, 0.046],
                ],
                10,
                2,
            );
            add_hoof(kit, 0.65 + lean, leg_z);
        }
    }

    fn add_bridle(&self, kit: &mut FigureKit) {
        let tilt = self.tilt();
        let mut add_strap = |points: &[[f64; 3]]| {
            let rings: Vec<Ring> = points.iter().map(|&[x, y, z]| tilt([x, y, z, 0.011, 0.011])).collect();
            kit.tube(&rings, 5, 1);
        };
        let loop_around = |x: f64, y: f64, axis: [f64; 2], half_height: f64, half_width: f64| -> [[f64; 3]; 9] {
            std::array::from_fn(|i| {
                let angle = (i as f64 * PI) / 4.0;
                let along = js::cos(angle) * half_height;
                [x + along * axis[0], y + along * axis[1], js::sin(angle) * half_width]
            })
        };
        add_strap(&loop_around(1.555, 1.755, [0.8, 0.6], 0.094, 0.067));
        add_strap(&loop_around(1.2, 2.17, [0.75, 0.66], 0.176, 0.104));
        if let Some(hand) = self.options.reins {
            for side in [1.0, -1.0] {
                let middle = [(1.6 + hand[0]) / 2.0, (1.68 + hand[1]) / 2.0 - 0.06, side * 0.12 + hand[2] * 0.4];
                add_strap(&[[1.6, 1.68, side * 0.066], middle, hand]);
            }
        }
    }
}

fn add_hoof(kit: &mut FigureKit, x: f64, z: f64) {
    kit.tube(&[[x - 0.012, 0.085, z, 0.058, 0.055], [x + 0.012, 0.045, z, 0.074, 0.068], [x + 0.03, 0.004, z, 0.088, 0.08]], 9, 1);
}

fn add_raised_leg(kit: &mut FigureKit, [x, y, leg_z]: [f64; 3], lift: f64) {
    kit.tube(
        &[
            [x, y, leg_z, 0.2, 0.125],
            [x + 0.14, y - 0.1, leg_z, 0.15, 0.105],
            [x + 0.36, y - 0.12 + lift * 0.7, leg_z, 0.095, 0.075],
            [x + 0.5, y - 0.1 + lift, leg_z, 0.078, 0.07],
            [x + 0.51, y - 0.24 + lift, leg_z, 0.05, 0.044],
            [x + 0.45, y - 0.42 + lift, leg_z, 0.045, 0.04],
            [x + 0.39, y - 0.52 + lift, leg_z, 0.057, 0.052],
            [x + 0.4, y - 0.58 + lift, leg_z, 0.045, 0.044],
        ],
        10,
        2,
    );
    kit.tube(
        &[
            [x + 0.4, y - 0.57 + lift, leg_z, 0.055, 0.055],
            [x + 0.44, y - 0.63 + lift, leg_z, 0.07, 0.065],
            [x + 0.5, y - 0.68 + lift, leg_z, 0.078, 0.072],
        ],
        9,
        1,
    );
}
