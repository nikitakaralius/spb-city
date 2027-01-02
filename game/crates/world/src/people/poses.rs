use std::f64::consts::PI;

use shared::js::{cos, max, min, sin};
use shared::people::{Grip, Pose};

use super::grips::shifted;

pub const TAU: f64 = PI * 2.0;

pub fn sin_turns(t: f64) -> f64 {
    sin(t * TAU)
}

/// Стоит свободно.
pub const RELAXED: Pose = Pose {
    left_arm: Some([0.0, 7.0, 0.0]),
    right_arm: Some([0.0, 7.0, 0.0]),
    left_elbow: Some(18.0),
    right_elbow: Some(14.0),
    left_leg: Some([4.0, 5.0]),
    right_leg: Some([-3.0, 4.0]),
    torso: Some([2.0, 0.0, 1.0]),
    ..EMPTY
};

/// Сидит прямо.
pub const SITTING: Pose = Pose {
    left_leg: Some([84.0, 6.0]),
    right_leg: Some([84.0, 6.0]),
    left_knee: Some(86.0),
    right_knee: Some(84.0),
    torso: Some([4.0, 0.0, 0.0]),
    left_arm: Some([26.0, 6.0, 0.0]),
    right_arm: Some([26.0, 6.0, 0.0]),
    left_elbow: Some(52.0),
    right_elbow: Some(52.0),
    free: Some(true),
    dy: Some(-0.4),
    ..EMPTY
};

/// Сидит, вытянув ноги.
pub const SITTING_RELAXED: Pose =
    Pose { left_leg: Some([92.0, 8.0]), right_leg: Some([90.0, 8.0]), left_knee: Some(66.0), right_knee: Some(70.0), ..SITTING };

const EMPTY: Pose = Pose {
    tilt: None,
    roll: None,
    dy: None,
    torso: None,
    head: None,
    left_arm: None,
    right_arm: None,
    left_elbow: None,
    right_elbow: None,
    left_leg: None,
    right_leg: None,
    left_knee: None,
    right_knee: None,
    left_foot: None,
    right_foot: None,
    pelvis_yaw: None,
    pelvis_roll: None,
    pelvis_shift: None,
    free: None,
    left_grip: None,
    right_grip: None,
};

/// Круг шага в радианах, округлённый, как в старой игре.
#[allow(clippy::approx_constant)]
const STEP_TURN: f64 = 6.2832;

fn sample_cycle(keys: [f64; 10], phase: f64) -> f64 {
    let phase = ((phase % 1.0) + 1.0) % 1.0 * 10.0;
    let index = phase as usize;
    let t = phase - index as f64;
    let [p0, p1, p2, p3] = [9, 0, 1, 2].map(|shift| keys[(index + shift) % 10]);
    p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
}

/// Обычный шаг: углы, которые потом правит походка.
#[derive(Clone, Copy, Debug)]
struct Step {
    torso: [f64; 3],
    head: [f64; 3],
    arms: [[f64; 3]; 2],
    elbows: [f64; 2],
    legs: [[f64; 2]; 2],
    knees: [f64; 2],
    feet: [f64; 2],
    pelvis_yaw: f64,
    pelvis_roll: f64,
    pelvis_shift: f64,
}

impl Step {
    fn at(phase: f64, stride: f64) -> Self {
        const HIP: [f64; 10] = [27.0, 25.0, 16.0, 6.0, -4.0, -13.0, -9.0, 8.0, 24.0, 29.0];
        const KNEE: [f64; 10] = [4.0, 15.0, 14.0, 7.0, 5.0, 10.0, 36.0, 60.0, 50.0, 18.0];
        const FOOT: [f64; 10] = [18.0, 3.0, 0.0, 0.0, -2.0, -14.0, -42.0, -30.0, -4.0, 12.0];
        let (swing, lift) = (sin(phase * STEP_TURN), cos(phase * STEP_TURN));
        let amount = min(stride, 1.2);
        let phases = [phase - 0.25, phase - 0.25 + 0.5];
        Self {
            torso: [4.0, 7.0 * swing * amount, -lift * amount],
            head: [0.0, -2.0 * swing * amount, 0.0],
            arms: [[-24.0 * swing * stride, 6.0, 0.0], [24.0 * swing * stride, 6.0, 0.0]],
            elbows: [16.0 + 10.0 * stride + 8.0 * max(0.0, -swing) * amount, 16.0 + 10.0 * stride + 8.0 * max(0.0, swing) * amount],
            legs: phases.map(|phase| [sample_cycle(HIP, phase) * stride, 1.5]),
            knees: phases.map(|phase| 4.0 + sample_cycle(KNEE, phase) * amount),
            feet: phases.map(|phase| sample_cycle(FOOT, phase) * amount),
            pelvis_yaw: -5.0 * swing * amount,
            pelvis_roll: 2.5 * lift * amount,
            pelvis_shift: -0.012 * lift * amount,
        }
    }

    /// Рука качается против своей ноги: подъём, отвод, поворот, сгиб локтя.
    fn swing_arm(&mut self, side: usize, arm: [f64; 4], degrees: f64) {
        let shift = if side == 0 { -degrees } else { degrees };
        self.arms[side] = [arm[0] + shift, arm[1], arm[2]];
        self.elbows[side] = arm[3];
    }

    fn pose(self) -> Pose {
        Pose {
            torso: Some(self.torso),
            head: Some(self.head),
            left_arm: Some(self.arms[0]),
            right_arm: Some(self.arms[1]),
            left_elbow: Some(self.elbows[0]),
            right_elbow: Some(self.elbows[1]),
            left_leg: Some(self.legs[0]),
            right_leg: Some(self.legs[1]),
            left_knee: Some(self.knees[0]),
            right_knee: Some(self.knees[1]),
            left_foot: Some(self.feet[0]),
            right_foot: Some(self.feet[1]),
            pelvis_yaw: Some(self.pelvis_yaw),
            pelvis_roll: Some(self.pelvis_roll),
            pelvis_shift: Some(self.pelvis_shift),
            ..EMPTY
        }
    }
}

/// Как человек идёт: размах и наклоны поверх обычного шага.
#[derive(Clone, Copy, Debug)]
pub struct WalkStyle {
    pub stride: f64,
    pub lean: f64,
    pub torso_twist: f64,
    pub head: f64,
    /// Насколько сильнее качаются бёдра.
    pub hips: Option<f64>,
    pub knee_bend: f64,
    /// Руки: подъём, отвод, поворот, сгиб локтя.
    pub left_arm: Option<[f64; 4]>,
    pub right_arm: Option<[f64; 4]>,
    /// Размах рук.
    pub left_swing: Option<f64>,
    pub right_swing: Option<f64>,
}

impl WalkStyle {
    pub const PLAIN: Self = Self {
        stride: 1.0,
        lean: 3.0,
        torso_twist: 1.0,
        head: -1.0,
        hips: None,
        knee_bend: 0.0,
        left_arm: None,
        right_arm: None,
        left_swing: None,
        right_swing: None,
    };

    /// Поза в доле круга от 0 до 1.
    pub fn pose(&self, t: f64) -> Pose {
        const ARM: [f64; 4] = [0.0, 5.0, 0.0, 16.0];
        let swing = sin_turns(t);
        let mut step = Step::at(t, self.stride);
        step.torso = [self.lean, step.torso[1] * self.torso_twist, step.torso[2]];
        step.head = [self.head, step.head[1], 0.0];
        if let Some(hips) = self.hips {
            step.pelvis_roll *= hips;
            step.pelvis_yaw *= 1.25;
        }
        step.knees = step.knees.map(|knee| knee + self.knee_bend);
        let degrees = 20.0 * swing;
        for (side, arm, amount, back) in [(0, self.left_arm, self.left_swing, -swing), (1, self.right_arm, self.right_swing, swing)] {
            let amount = amount.unwrap_or(if arm.is_some() { 0.1 } else { 1.0 });
            step.swing_arm(side, arm.unwrap_or(ARM), degrees * amount);
            if arm.is_none() {
                step.elbows[side] += 10.0 * max(0.0, back);
            }
        }
        step.pose()
    }
}

/// Бег ребёнка.
pub fn run_pose(t: f64) -> Pose {
    const ARM: [f64; 4] = [-4.0, 10.0, 0.0, 88.0];
    let swing = sin_turns(t);
    let mut step = Step::at(t, 1.35);
    step.torso = [11.0, 10.0 * swing, 0.0];
    step.knees = step.knees.map(|knee| knee + 22.0);
    let degrees = 20.0 * swing * 1.7;
    step.swing_arm(0, ARM, degrees);
    step.swing_arm(1, ARM, degrees);
    step.pose()
}

/// Стоит или сидит и чуть покачивается: заданное в `base` остаётся как есть.
pub fn idle_pose(t: f64, base: &Pose, amount: f64) -> Pose {
    let sway = sin_turns(t) * amount;
    let [lean, turn, tilt] = base.torso.unwrap_or([0.0; 3]);
    let [nod, look, head_tilt] = base.head.unwrap_or([0.0; 3]);
    Pose {
        left_leg: base.left_leg.or(Some([2.0 + 2.0 * sway, 4.0])),
        right_leg: base.right_leg.or(Some([-1.0 - 2.0 * sway, 4.0])),
        left_knee: base.left_knee.or(Some(4.0 + 3.0 * max(0.0, sway))),
        right_knee: base.right_knee.or(Some(4.0 + 3.0 * max(0.0, -sway))),
        pelvis_roll: base.pelvis_roll.or(Some(2.2 * sway)),
        pelvis_shift: base.pelvis_shift.or(Some(0.012 * sway)),
        torso: Some([lean + 0.7 * sin_turns(t * 2.0 + 0.1), turn + 2.0 * sway, tilt - 1.5 * sway]),
        head: Some([nod + 1.5 * sin_turns(t * 2.0), look + 5.0 * sin_turns(t + 0.3), head_tilt]),
        ..*base
    }
}

/// Добавляет позе хваты: руки чуть дрожат.
pub fn holding(t: f64, pose: Pose, right: Option<Grip>, left: Option<Grip>, jitter: f64) -> Pose {
    let offset = [jitter * 0.6 * sin_turns(t), jitter * sin_turns(t * 2.0 + 0.15), jitter * 0.6 * sin_turns(t * 2.0 + 0.4)];
    Pose {
        right_grip: right.map(|grip| shifted(&grip, offset)).or(pose.right_grip),
        left_grip: left.map(|grip| shifted(&grip, offset)).or(pose.left_grip),
        ..pose
    }
}
