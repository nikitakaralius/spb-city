use std::f64::consts::PI;

use super::kit::{FigureKit, Ring, add_feather, with_far_box};
use crate::geometry::{MeshBuilder, Rgb};
use crate::js::{cos, sin};

const GILT_MATERIAL: f64 = 11.0;
const GILT: Rgb = [255.0, 190.0, 70.0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LionPose {
    #[default]
    Sitting,
    Lying,
    Standing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LionOptions {
    pub pose: LionPose,
    /// Стоящий держит лапу на шаре. Сам шар кладёт вызывающий.
    pub has_paw_on_ball: bool,
    pub has_gilt_wings: bool,
}

/// Лев мордой вдоль оси x.
#[allow(clippy::too_many_arguments)]
pub fn add_lion(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, turn: f64, material: f64, color: Rgb, options: LionOptions) {
    with_far_box(builder, |builder| {
        builder.placed(x, z, turn, |builder| {
            let kit = &mut FigureKit { builder, base_y: y, scale, material, color, is_low: false };
            match options.pose {
                LionPose::Sitting => add_sitting_body(kit),
                LionPose::Lying => add_lying_body(kit),
                LionPose::Standing => add_standing_body(kit, options.has_paw_on_ball),
            }
            add_mane_and_head(kit, options.pose);
            if options.has_gilt_wings {
                add_gilt_wings(kit);
            }
        });
    });
}

fn add_sitting_body(kit: &mut FigureKit) {
    kit.tube(
        &[
            [-0.42, 0.13, 0.0, 0.12, 0.15],
            [-0.36, 0.24, 0.0, 0.2, 0.2],
            [-0.2, 0.42, 0.0, 0.21, 0.185],
            [0.0, 0.58, 0.0, 0.2, 0.17],
            [0.13, 0.72, 0.0, 0.17, 0.15],
        ],
        13,
        2,
    );
    for side in [1.0, -1.0] {
        kit.ball([-0.24, 0.2, side * 0.14], [0.21, 0.2, 0.1], 10);
        kit.tube(
            &[[-0.2, 0.07, side * 0.2, 0.07, 0.06], [-0.02, 0.05, side * 0.22, 0.055, 0.06], [0.1, 0.035, side * 0.22, 0.035, 0.06]],
            7,
            1,
        );
        kit.tube(
            &[
                [0.1, 0.66, side * 0.1, 0.12, 0.08],
                [0.16, 0.44, side * 0.115, 0.075, 0.062],
                [0.17, 0.22, side * 0.115, 0.055, 0.05],
                [0.17, 0.08, side * 0.115, 0.055, 0.052],
                [0.24, 0.045, side * 0.115, 0.045, 0.065],
                [0.3, 0.03, side * 0.115, 0.025, 0.055],
            ],
            9,
            2,
        );
    }
    kit.tube(
        &[
            [-0.44, 0.1, 0.0, 0.045, 0.045],
            [-0.6, 0.12, 0.05, 0.035, 0.035],
            [-0.66, 0.3, 0.1, 0.03, 0.03],
            [-0.58, 0.42, 0.1, 0.045, 0.045],
            [-0.52, 0.44, 0.1, 0.02, 0.02],
        ],
        7,
        2,
    );
}

fn add_long_body(kit: &mut FigureKit, body_y: f64) {
    kit.tube(
        &[
            [-0.62, body_y + 0.02, 0.0, 0.13, 0.12],
            [-0.5, body_y + 0.03, 0.0, 0.2, 0.18],
            [-0.2, body_y, 0.0, 0.185, 0.17],
            [0.12, body_y + 0.02, 0.0, 0.2, 0.175],
            [0.34, body_y + 0.08, 0.0, 0.19, 0.16],
            [0.44, body_y + 0.16, 0.0, 0.14, 0.13],
        ],
        13,
        2,
    );
}

fn add_lying_body(kit: &mut FigureKit) {
    add_long_body(kit, 0.24);
    for side in [1.0, -1.0] {
        kit.ball([-0.46, 0.2, side * 0.15], [0.2, 0.19, 0.09], 10);
        kit.tube(
            &[[-0.42, 0.06, side * 0.2, 0.07, 0.07], [-0.2, 0.05, side * 0.22, 0.055, 0.06], [-0.08, 0.035, side * 0.22, 0.035, 0.06]],
            7,
            1,
        );
        kit.tube(
            &[
                [0.26, 0.28, side * 0.14, 0.12, 0.08],
                [0.24, 0.1, side * 0.17, 0.08, 0.07],
                [0.45, 0.07, side * 0.17, 0.062, 0.062],
                [0.66, 0.06, side * 0.17, 0.055, 0.065],
                [0.75, 0.035, side * 0.17, 0.03, 0.06],
            ],
            8,
            2,
        );
    }
    let tail = [
        [-0.62, 0.2, 0.0, 0.045, 0.045],
        [-0.78, 0.1, 0.08, 0.035, 0.035],
        [-0.7, 0.05, 0.24, 0.03, 0.03],
        [-0.5, 0.05, 0.3, 0.045, 0.045],
        [-0.42, 0.05, 0.3, 0.015, 0.015],
    ];
    kit.tube(&tail, 7, 2);
}

fn add_standing_body(kit: &mut FigureKit, has_paw_on_ball: bool) {
    add_long_body(kit, 0.55);
    for side in [1.0, -1.0] {
        let step = side * 0.1;
        let paw_lift = if side > 0.0 && has_paw_on_ball { 0.16 } else { 0.0 };
        kit.tube(
            &[
                [-0.5, 0.55, side * 0.09, 0.18, 0.09],
                [-0.44 + step * 0.5, 0.36, side * 0.11, 0.1, 0.07],
                [-0.56 + step, 0.2, side * 0.11, 0.05, 0.05],
                [-0.52 + step, 0.06, side * 0.11, 0.05, 0.05],
                [-0.44 + step, 0.03, side * 0.11, 0.035, 0.06],
            ],
            8,
            2,
        );
        kit.tube(
            &[
                [0.3, 0.6, side * 0.1, 0.15, 0.085],
                [0.32 - step, 0.38, side * 0.115, 0.08, 0.065],
                [0.34 - step + paw_lift, 0.2 + paw_lift, side * 0.115, 0.05, 0.05],
                [0.36 - step + paw_lift * 1.4, 0.06 + paw_lift, side * 0.115, 0.05, 0.05],
                [0.44 - step + paw_lift * 1.4, 0.03 + paw_lift, side * 0.115, 0.035, 0.06],
            ],
            8,
            2,
        );
    }
    let tail = [
        [-0.64, 0.6, 0.0, 0.045, 0.045],
        [-0.78, 0.5, 0.0, 0.035, 0.035],
        [-0.82, 0.26, 0.02, 0.028, 0.028],
        [-0.92, 0.18, 0.03, 0.045, 0.045],
        [-0.98, 0.2, 0.03, 0.015, 0.015],
    ];
    kit.tube(&tail, 7, 2);
}

fn add_mane_and_head(kit: &mut FigureKit, pose: LionPose) {
    let [chest_forward, chest_lift] = match pose {
        LionPose::Sitting => [0.0, 0.0],
        LionPose::Lying => [0.42, -0.28],
        LionPose::Standing => [0.42, -0.1],
    };
    let chest = |[x, y, z, rx, rz]: Ring| [x + chest_forward, y + chest_lift, z, rx, rz];
    kit.cloth(
        &[
            chest([0.0, 0.58, 0.0, 0.2, 0.18]),
            chest([0.07, 0.74, 0.0, 0.235, 0.215]),
            chest([0.13, 0.88, 0.0, 0.225, 0.225]),
            chest([0.15, 1.0, 0.0, 0.16, 0.17]),
            chest([0.12, 1.08, 0.0, 0.07, 0.08]),
        ],
        15,
        2,
        17.0,
    );
    kit.tube(
        &[
            chest([0.12, 0.96, 0.0, 0.13, 0.13]),
            chest([0.24, 0.955, 0.0, 0.13, 0.125]),
            chest([0.32, 0.935, 0.0, 0.105, 0.1]),
            chest([0.385, 0.915, 0.0, 0.066, 0.056]),
            chest([0.44, 0.905, 0.0, 0.05, 0.05]),
            chest([0.455, 0.9, 0.0, 0.02, 0.02]),
        ],
        11,
        2,
    );
    for side in [1.0, -1.0] {
        kit.ball([0.405 + chest_forward, 0.865 + chest_lift, side * 0.036], [0.062, 0.045, 0.05], 8);
        kit.ball([0.27 + chest_forward, 0.875 + chest_lift, side * 0.085], [0.08, 0.075, 0.05], 7);
        kit.ball([0.335 + chest_forward, 0.995 + chest_lift, side * 0.052], [0.04, 0.02, 0.038], 6);
        kit.ball([0.36 + chest_forward, 0.965 + chest_lift, side * 0.055], [0.018, 0.017, 0.02], 6);
        kit.tube(
            &[
                chest([0.17, 1.03, side * 0.12, 0.045, 0.04]),
                chest([0.17, 1.09, side * 0.15, 0.04, 0.03]),
                chest([0.19, 1.13, side * 0.155, 0.012, 0.012]),
            ],
            6,
            1,
        );
    }
    kit.ball([0.46 + chest_forward, 0.925 + chest_lift, 0.0], [0.024, 0.022, 0.04], 6);
    kit.tube(&[chest([0.3, 0.83, 0.0, 0.05, 0.07]), chest([0.4, 0.815, 0.0, 0.036, 0.05]), chest([0.43, 0.81, 0.0, 0.012, 0.02])], 7, 1);
    for lock in 0..13 {
        let angle = (f64::from(lock) / 12.0 - 0.5) * 4.9;
        let (cos_angle, sin_angle, is_odd) = (cos(angle), sin(angle), f64::from(lock & 1));
        kit.cloth(
            &[
                chest([0.2, 0.93 + cos_angle * 0.13, sin_angle * 0.13, 0.04, 0.05]),
                chest([0.215 - is_odd * 0.03, 0.93 + cos_angle * 0.2, sin_angle * 0.195, 0.05, 0.05]),
                chest([0.15 - is_odd * 0.03, 0.9 + cos_angle * 0.27, sin_angle * 0.25, 0.04, 0.045]),
                chest([0.08, 0.82 + cos_angle * 0.28, sin_angle * 0.255, 0.012, 0.015]),
            ],
            6,
            2,
            4.0,
        );
    }
    for lock in -2..3 {
        let z = f64::from(lock) * 0.065;
        kit.cloth(
            &[
                chest([0.23, 0.78, z, 0.04, 0.045]),
                chest([0.26, 0.68, z * 1.15, 0.045, 0.05]),
                chest([0.24, 0.56, z * 1.1, 0.03, 0.035]),
                chest([0.24, 0.49, z, 0.008, 0.01]),
            ],
            6,
            2,
            4.0,
        );
    }
}

/// Крылья как у грифонов Банковского моста.
fn add_gilt_wings(kit: &mut FigureKit) {
    let (scale, base_y) = (kit.scale, kit.base_y);
    for side in [1.0, -1.0] {
        // перья в ряду, длина, ширина, вынос ряда
        for (count, reach, width, layer) in [(8, 0.98, 1.0, 0.0), (7, 0.6, 1.5, 0.022), (5, 0.34, 1.5, 0.04)] {
            for i in 0..count {
                let t = f64::from(i) / f64::from(count - 1);
                let angle = ((98.0 + 76.0 * t) * PI) / 180.0;
                let length = reach * (1.0 - 0.34 * t * t);
                let root = [-0.02 - 0.1 * t, 0.52, side * (0.15 + layer)];
                let tip = [root[0] + cos(angle) * length, root[1] + sin(angle) * length, root[2] + side * (0.04 + 0.13 * length)];
                let place = |[x, y, z]: [f64; 3]| [x * scale, base_y + y * scale, z * scale];
                add_feather(kit.builder, place(root), place(tip), 0.075 * scale * width, [0.0, 0.08, side * 0.99], GILT_MATERIAL, GILT);
            }
        }
    }
}
