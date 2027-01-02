use super::{Grip, GripRoot, Pose};
use crate::js;

/// Медленнее этого человек стоит, м/с.
pub const STILL: f64 = 0.1;

/// Фаза шага в радианах и скорость, м/с.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gait {
    pub phase: f64,
    pub pace: f64,
}

/// Шаг и прицел: наклон ствола в градусах, отдача от 0 до 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aim {
    pub gait: Gait,
    pub pitch: f64,
    pub kick: f64,
}

/// Углы ног.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Legs {
    pub left_leg: [f64; 2],
    pub right_leg: [f64; 2],
    pub left_knee: f64,
    pub right_knee: f64,
}

impl From<Legs> for Pose {
    fn from(legs: Legs) -> Self {
        Self {
            left_leg: Some(legs.left_leg),
            right_leg: Some(legs.right_leg),
            left_knee: Some(legs.left_knee),
            right_knee: Some(legs.right_knee),
            ..Self::default()
        }
    }
}

fn run_share(pace: f64) -> f64 {
    js::clamp((pace - 1.6) / 3.0, 0.0, 1.0)
}

pub fn legs(Gait { phase, pace }: Gait) -> Legs {
    let run = run_share(pace);
    let (swing, lift) = if pace < STILL { (0.0, 0.0) } else { (20.0 + 20.0 * run, 26.0 + 52.0 * run) };
    let (s, c) = (js::sin(phase), js::cos(phase));
    Legs {
        left_leg: [swing * s + 6.0 * run, 3.0],
        right_leg: [-swing * s + 6.0 * run, 3.0],
        left_knee: 6.0 + lift * js::max(0.0, c),
        right_knee: 6.0 + lift * js::max(0.0, -c),
    }
}

pub fn walk_pose(gait: Gait) -> Pose {
    let run = run_share(gait.pace);
    let swing = if gait.pace < STILL { 0.0 } else { (18.0 + 26.0 * run) * js::sin(gait.phase) };
    Pose {
        left_arm: Some([-swing, 7.0, 0.0]),
        right_arm: Some([swing * 0.8 + 6.0 * run, 9.0, 0.0]),
        left_elbow: Some(14.0 + 66.0 * run),
        right_elbow: Some(14.0 + 60.0 * run),
        torso: Some([9.0 * run, 0.0, 0.0]),
        head: Some([-6.0 * run, 0.0, 0.0]),
        ..legs(gait).into()
    }
}

/// Целится с двух рук, на ходу ноги шагают.
pub fn aim_pose(Aim { gait, pitch, kick }: Aim) -> Pose {
    const STANCE: Legs = Legs { left_leg: [14.0, 7.0], right_leg: [-12.0, 7.0], left_knee: 14.0, right_knee: 8.0 };
    let stance = if gait.pace < STILL { STANCE } else { legs(gait) };
    let lift = 88.0 + pitch + kick * 9.0;
    Pose {
        torso: Some([4.0, 0.0, 0.0]),
        head: Some([-pitch * 0.6, 0.0, 0.0]),
        right_arm: Some([lift, -17.0, 0.0]),
        right_elbow: Some(3.0),
        left_arm: Some([lift - 3.0, -30.0, 0.0]),
        left_elbow: Some(9.0),
        ..stance.into()
    }
}

fn on_bar(side: f64) -> Grip {
    Grip {
        hand_point: [0.21 * side, 0.94, 0.42],
        finger_direction: [0.1 * side, -0.35, 1.0],
        palm_normal: [0.0, -1.0, -0.35],
        elbow_direction: Some([0.7 * side, -0.6, -0.3]),
        root: GripRoot::Feet,
        weight: None,
        intended_arm: None,
    }
}

/// Едет на самокате: руки на руле, одна нога впереди. `pitch`: куда смотрит, в градусах.
pub fn ride_pose(pitch: f64) -> Pose {
    Pose {
        left_leg: Some([16.0, 4.0]),
        left_knee: Some(14.0),
        right_leg: Some([-12.0, 6.0]),
        right_knee: Some(12.0),
        torso: Some([6.0, 0.0, 0.0]),
        head: Some([-6.0 - pitch * 0.6, 0.0, 0.0]),
        left_arm: Some([52.0, 8.0, 0.0]),
        right_arm: Some([52.0, 8.0, 0.0]),
        left_elbow: Some(34.0),
        right_elbow: Some(34.0),
        left_grip: Some(on_bar(1.0)),
        right_grip: Some(on_bar(-1.0)),
        ..Pose::default()
    }
}
