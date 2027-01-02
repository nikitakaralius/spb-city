use super::kit::{FigureKit, Head, Ring, add_head, is_low_detail, with_far_box};
use crate::geometry::{MeshBuilder, Rgb};

/// Розовый мрамор: статуи из него без одежды.
const NUDE_MATERIAL: f64 = 16.0;
const SEAT_SHIFT: f64 = -0.86;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArmPose {
    #[default]
    Down,
    Forward,
    Up,
}

/// Чем статуя отличается от обычной стоящей фигуры.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FigureOptions {
    /// Не задано: грубая выше двенадцати метров.
    pub is_low_detail: Option<bool>,
    pub right_arm: ArmPose,
    pub left_arm: ArmPose,
    pub has_beard: bool,
    pub has_wreath: bool,
    pub has_wings: bool,
    pub has_cloak: bool,
    /// Повязка на бёдрах.
    pub has_loincloth: bool,
    /// Платье до земли.
    pub has_robe: bool,
    /// Не задано: по материалу.
    pub is_nude: Option<bool>,
    pub is_seated: bool,
    pub is_striding: bool,
    /// Держит над собой свод.
    pub is_atlant: bool,
}

/// Статуя в полный рост.
#[allow(clippy::too_many_arguments)]
pub fn add_statue(
    builder: &mut MeshBuilder,
    [x, y, z]: [f64; 3],
    scale: f64,
    turn: f64,
    material: f64,
    color: Rgb,
    options: FigureOptions,
) {
    let is_low = is_low_detail(options.is_low_detail, y);
    let figure = Figure {
        options,
        is_nude: options.is_nude.unwrap_or(material == NUDE_MATERIAL),
        up: if options.is_seated { SEAT_SHIFT } else { 0.0 },
    };
    with_far_box(builder, |builder| {
        builder.placed(x, z, turn, |builder| figure.build(&mut FigureKit { builder, base_y: y, scale, material, color, is_low }));
    });
}

struct Figure {
    options: FigureOptions,
    is_nude: bool,
    /// Насколько сидящий ниже стоящего.
    up: f64,
}

impl Figure {
    fn seat(&self) -> impl Fn(Ring) -> Ring + use<> {
        let up = self.up;
        move |[x, y, z, rx, rz]| [x, y + up, z, rx, rz]
    }

    fn build(&self, kit: &mut FigureKit) {
        let options = &self.options;
        let forward = if options.is_atlant { 0.05 } else { 0.0 };
        let (has_beard, has_wreath) = (options.has_beard, options.has_wreath);
        add_head(kit, Head { up: self.up, forward, is_low: kit.is_low, has_beard, has_wreath });
        self.add_torso(kit);
        for side in [-1.0, 1.0] {
            self.add_leg(kit, side);
            self.add_arm(kit, side);
        }
        if options.has_robe {
            self.add_robe(kit);
        }
        if options.has_loincloth {
            self.add_loincloth(kit);
        }
        if options.has_cloak {
            self.add_cloak(kit);
        }
        if options.has_wings {
            kit.wings(1.3 + self.up, 0.95, 0.55);
        }
    }

    fn add_torso(&self, kit: &mut FigureKit) {
        let (seat, seat_shift) = (self.seat(), self.up);
        if self.is_nude {
            kit.tube(
                &[
                    [-0.01, 0.83, 0.0, 0.1, 0.15],
                    [-0.01, 0.92, 0.0, 0.115, 0.168],
                    [0.0, 1.02, 0.0, 0.1, 0.146],
                    [0.01, 1.1, 0.0, 0.097, 0.138],
                    [0.02, 1.21, 0.0, 0.118, 0.162],
                    [0.025, 1.33, 0.0, 0.126, 0.188],
                    [0.01, 1.42, 0.0, 0.1, 0.2],
                    [0.0, 1.475, 0.0, 0.065, 0.13],
                ]
                .map(&seat),
                14,
                2,
            );
            for side in [1.0, -1.0] {
                kit.ball([0.1, 1.325 + seat_shift, side * 0.082], [0.05, 0.062, 0.085], 8);
                kit.ball([-0.0, 1.415 + seat_shift, side * 0.205], [0.072, 0.085, 0.068], 8);
                kit.ball([-0.075, 0.9 + seat_shift, side * 0.078], [0.075, 0.095, 0.08], 8);
                kit.ball([-0.075, 1.3 + seat_shift, side * 0.09], [0.055, 0.12, 0.075], 8);
                if !kit.is_low {
                    for ring_y in [1.06, 1.135, 1.205] {
                        kit.ball([0.093, ring_y + seat_shift, side * 0.034], [0.022, 0.034, 0.032], 6);
                    }
                }
            }
        } else if !self.options.has_robe {
            let hem = if self.options.is_seated { 0.8 } else { 0.66 };
            kit.cloth(
                &[
                    [-0.01, hem, 0.0, 0.15, 0.2],
                    [0.0, 0.84, 0.0, 0.135, 0.18],
                    [0.01, 1.0, 0.0, 0.112, 0.155],
                    [0.015, 1.12, 0.0, 0.115, 0.158],
                    [0.03, 1.3, 0.0, 0.138, 0.192],
                    [0.01, 1.42, 0.0, 0.11, 0.2],
                    [0.0, 1.48, 0.0, 0.065, 0.12],
                ]
                .map(&seat),
                11,
                2,
                8.0,
            );
        }
    }

    fn add_leg(&self, kit: &mut FigureKit, side: f64) {
        let (leg_color, leg_uv) = if self.is_nude { (kit.material, None) } else { (kit.cloth_material(), Some(5.0)) };
        if self.options.is_seated {
            kit.tube_of(
                &[
                    [0.0, 0.06, side * 0.1, 0.11, 0.1],
                    [0.2, 0.05, side * 0.24, 0.1, 0.09],
                    [0.4, -0.04, side * 0.3, 0.075, 0.07],
                    [0.36, -0.24, side * 0.31, 0.066, 0.062],
                    [0.3, -0.44, side * 0.3, 0.045, 0.042],
                    [0.29, -0.52, side * 0.3, 0.04, 0.04],
                ],
                9,
                2,
                leg_color,
                leg_uv,
            );
            kit.tube(
                &[
                    [0.27, -0.54, side * 0.3, 0.035, 0.04],
                    [0.4, -0.57, side * 0.31, 0.032, 0.038],
                    [0.47, -0.575, side * 0.31, 0.018, 0.026],
                ],
                7,
                1,
            );
        } else if !self.options.has_robe {
            let foot_forward = if self.options.is_striding { side * 0.17 } else { side * 0.035 };
            kit.tube_of(
                &[
                    [0.0, 0.93, side * 0.085, 0.105, 0.095],
                    [foot_forward * 0.35 + 0.015, 0.72, side * 0.098, 0.092, 0.086],
                    [foot_forward * 0.6 + 0.02, 0.5, side * 0.1, 0.06, 0.057],
                    [foot_forward * 0.8 - 0.018, 0.36, side * 0.102, 0.064, 0.06],
                    [foot_forward * 0.95 - 0.012, 0.2, side * 0.1, 0.045, 0.042],
                    [foot_forward, 0.08, side * 0.1, 0.036, 0.034],
                ],
                9,
                2,
                leg_color,
                leg_uv,
            );
            kit.tube(
                &[
                    [foot_forward - 0.035, 0.045, side * 0.1, 0.04, 0.036],
                    [foot_forward + 0.07, 0.035, side * 0.105, 0.036, 0.046],
                    [foot_forward + 0.16, 0.02, side * 0.115, 0.018, 0.042],
                ],
                7,
                1,
            );
        }
    }

    fn add_arm(&self, kit: &mut FigureKit, side: f64) {
        let seat_shift = self.up;
        let pose = if side > 0.0 { self.options.right_arm } else { self.options.left_arm };
        let is_bare = self.is_nude || self.options.has_robe;
        let (material, folds) = if is_bare { (kit.material, None) } else { (kit.cloth_material(), Some(3.0)) };
        let mut arm = vec![[0.0, 1.42 + seat_shift, side * 0.2, 0.062, 0.058]];
        arm.extend(match pose {
            _ if self.options.is_atlant => vec![
                [0.03, 1.55, side * 0.31, 0.058, 0.054],
                [0.05, 1.665, side * 0.36, 0.045, 0.045],
                [-0.0, 1.735, side * 0.3, 0.05, 0.045],
                [-0.05, 1.765, side * 0.2, 0.032, 0.032],
                [-0.07, 1.775, side * 0.12, 0.035, 0.045],
            ],
            ArmPose::Up => vec![
                [0.07, 1.55 + seat_shift, side * 0.29, 0.055, 0.05],
                [0.12, 1.67 + seat_shift, side * 0.33, 0.042, 0.042],
                [0.15, 1.83 + seat_shift, side * 0.33, 0.042, 0.038],
                [0.17, 1.95 + seat_shift, side * 0.31, 0.028, 0.028],
            ],
            ArmPose::Forward => vec![
                [0.13, 1.36 + seat_shift, side * 0.27, 0.055, 0.05],
                [0.27, 1.35 + seat_shift, side * 0.28, 0.042, 0.042],
                [0.42, 1.41 + seat_shift, side * 0.26, 0.04, 0.037],
                [0.55, 1.46 + seat_shift, side * 0.24, 0.027, 0.027],
            ],
            ArmPose::Down => vec![
                [-0.03, 1.28 + seat_shift, side * 0.265, 0.055, 0.05],
                [-0.05, 1.14 + seat_shift, side * 0.28, 0.042, 0.042],
                [0.05, 1.0 + seat_shift, side * 0.27, 0.04, 0.036],
                [0.16, 0.93 + seat_shift, side * 0.24, 0.027, 0.027],
            ],
        });
        kit.tube_of(&arm, 8, 2, material, folds);
        if !self.options.is_atlant {
            let [x, y, z, ..] = arm[arm.len() - 1];
            let lift = if pose == ArmPose::Down { -0.02 } else { 0.02 };
            kit.ball([x + 0.04, y + lift, z], [0.048, 0.032, 0.03], 6);
        }
    }

    fn add_robe(&self, kit: &mut FigureKit) {
        let seat = self.seat();
        if self.options.is_seated {
            kit.cloth(
                &[
                    [0.0, 1.48, 0.0, 0.06, 0.12],
                    [0.01, 1.4, 0.0, 0.115, 0.2],
                    [0.03, 1.28, 0.0, 0.135, 0.18],
                    [0.02, 1.1, 0.0, 0.115, 0.15],
                    [0.0, 0.95, 0.0, 0.14, 0.18],
                    [0.02, 0.84, 0.0, 0.17, 0.22],
                ]
                .map(&seat),
                12,
                2,
                10.0,
            );
            kit.cloth(
                &[
                    [0.02, 0.04, 0.0, 0.15, 0.22],
                    [0.26, 0.06, 0.0, 0.13, 0.25],
                    [0.43, -0.03, 0.0, 0.11, 0.24],
                    [0.42, -0.3, 0.0, 0.1, 0.23],
                    [0.4, -0.58, 0.0, 0.13, 0.26],
                ],
                12,
                2,
                11.0,
            );
        } else {
            kit.cloth(
                &[
                    [0.0, 1.48, 0.0, 0.065, 0.13],
                    [0.01, 1.41, 0.0, 0.115, 0.2],
                    [0.03, 1.29, 0.0, 0.138, 0.18],
                    [0.015, 1.1, 0.0, 0.108, 0.142],
                    [0.0, 0.95, 0.01, 0.135, 0.18],
                    [0.03, 0.72, 0.02, 0.155, 0.19],
                    [0.05, 0.45, 0.02, 0.165, 0.195],
                    [0.02, 0.2, 0.0, 0.19, 0.215],
                    [0.0, 0.01, 0.0, 0.23, 0.25],
                ],
                14,
                2,
                12.0,
            );
        }
        kit.cloth(
            &[[0.03, 1.5, 0.12, 0.06, 0.05], [0.13, 1.3, 0.03, 0.05, 0.09], [0.1, 1.08, -0.08, 0.06, 0.1], [0.02, 0.93, -0.18, 0.06, 0.07]]
                .map(&seat),
            7,
            2,
            4.0,
        );
    }

    fn add_loincloth(&self, kit: &mut FigureKit) {
        let seat = self.seat();
        let cloth_material = if self.options.is_atlant { kit.material } else { kit.cloth_material() };
        kit.tube_of(
            &[
                [-0.01, 1.03, 0.0, 0.112, 0.158],
                [-0.02, 0.99, 0.0, 0.135, 0.182],
                [-0.03, 0.9, 0.0, 0.163, 0.202],
                [-0.015, 0.8, 0.0, 0.158, 0.207],
                [0.0, 0.7, 0.01, 0.142, 0.2],
                [0.01, 0.66, 0.02, 0.13, 0.19],
            ]
            .map(&seat),
            14,
            2,
            cloth_material,
            Some(9.0),
        );
        kit.tube_of(
            &[[-0.01, 1.05, 0.0, 0.124, 0.17], [-0.01, 1.02, 0.0, 0.14, 0.186], [-0.01, 0.98, 0.0, 0.134, 0.18]].map(&seat),
            14,
            1,
            cloth_material,
            Some(3.0),
        );
        kit.tube_of(
            &[
                [0.125, 1.0, 0.03, 0.045, 0.06],
                [0.15, 0.85, 0.04, 0.04, 0.075],
                [0.15, 0.7, 0.05, 0.035, 0.08],
                [0.14, 0.54, 0.05, 0.02, 0.06],
            ]
            .map(&seat),
            7,
            2,
            cloth_material,
            Some(4.0),
        );
    }

    fn add_cloak(&self, kit: &mut FigureKit) {
        let cloak = if self.options.is_seated {
            [
                [-0.03, 1.47, 0.0, 0.07, 0.18],
                [-0.13, 1.3, 0.0, 0.06, 0.23],
                [-0.22, 1.05, 0.0, 0.06, 0.29],
                [-0.36, 0.8, 0.0, 0.06, 0.36],
                [-0.62, 0.66, 0.0, 0.055, 0.4],
                [-0.92, 0.6, 0.0, 0.03, 0.36],
            ]
        } else {
            [
                [-0.03, 1.47, 0.0, 0.075, 0.18],
                [-0.12, 1.3, 0.0, 0.06, 0.23],
                [-0.17, 1.0, 0.0, 0.065, 0.27],
                [-0.24, 0.6, 0.0, 0.07, 0.31],
                [-0.32, 0.2, 0.0, 0.06, 0.32],
                [-0.36, 0.03, 0.0, 0.05, 0.32],
            ]
        };
        kit.cloth(&cloak.map(self.seat()), 12, 2, 12.0);
    }
}
