use crate::math::lerp;

/// Откуда отсчитаны точки хвата.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GripRoot {
    #[default]
    Chest,
    /// От стоп.
    Feet,
    /// От таза.
    Hip,
}

/// Хват кисти: где ладонь, куда пальцы и куда смотрит ладонь; в метрах от стоп человека ростом 1,84.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub hand_point: [f64; 3],
    pub finger_direction: [f64; 3],
    pub palm_normal: [f64; 3],
    pub elbow_direction: Option<[f64; 3]>,
    pub root: GripRoot,
    /// Насколько рука дотянута до хвата, от 0 до 1. Пустое значит единицу.
    pub weight: Option<f64>,
    /// Углы руки, для которых хват задуман: другая рука его отменяет.
    pub intended_arm: Option<[f64; 3]>,
}

/// Поза человека: углы в градусах. Чего нет, берётся из нейтральной.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub tilt: Option<f64>,
    pub roll: Option<f64>,
    /// Сдвиг тела по высоте.
    pub dy: Option<f64>,
    pub torso: Option<[f64; 3]>,
    pub head: Option<[f64; 3]>,
    pub left_arm: Option<[f64; 3]>,
    pub right_arm: Option<[f64; 3]>,
    pub left_elbow: Option<f64>,
    pub right_elbow: Option<f64>,
    pub left_leg: Option<[f64; 2]>,
    pub right_leg: Option<[f64; 2]>,
    pub left_knee: Option<f64>,
    pub right_knee: Option<f64>,
    pub left_foot: Option<f64>,
    pub right_foot: Option<f64>,
    pub pelvis_yaw: Option<f64>,
    pub pelvis_roll: Option<f64>,
    pub pelvis_shift: Option<f64>,
    /// Ноги не ставятся на землю.
    pub free: Option<bool>,
    pub left_grip: Option<Grip>,
    pub right_grip: Option<Grip>,
}

impl Pose {
    /// Поза, в которой ничего не задано.
    pub const EMPTY: Self = Self {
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
}

fn mix_number(from: Option<f64>, to: Option<f64>, part: f64) -> Option<f64> {
    match (from, to) {
        (Some(from), Some(to)) => Some(lerp(from, to, part)),
        (from, to) => to.or(from),
    }
}

fn mix_angles<const SIZE: usize>(from: Option<[f64; SIZE]>, to: Option<[f64; SIZE]>, part: f64) -> Option<[f64; SIZE]> {
    match (from, to) {
        (Some(from), Some(to)) => Some(std::array::from_fn(|i| lerp(from[i], to[i], part))),
        (from, to) => to.or(from),
    }
}

/// Поза между двумя другими: берёт всё, что задано в `to`, остальное оставляет от `from`.
pub fn mix_pose(from: &Pose, to: &Pose, part: f64) -> Pose {
    Pose {
        tilt: mix_number(from.tilt, to.tilt, part),
        roll: mix_number(from.roll, to.roll, part),
        dy: mix_number(from.dy, to.dy, part),
        torso: mix_angles(from.torso, to.torso, part),
        head: mix_angles(from.head, to.head, part),
        left_arm: mix_angles(from.left_arm, to.left_arm, part),
        right_arm: mix_angles(from.right_arm, to.right_arm, part),
        left_elbow: mix_number(from.left_elbow, to.left_elbow, part),
        right_elbow: mix_number(from.right_elbow, to.right_elbow, part),
        left_leg: mix_angles(from.left_leg, to.left_leg, part),
        right_leg: mix_angles(from.right_leg, to.right_leg, part),
        left_knee: mix_number(from.left_knee, to.left_knee, part),
        right_knee: mix_number(from.right_knee, to.right_knee, part),
        left_foot: mix_number(from.left_foot, to.left_foot, part),
        right_foot: mix_number(from.right_foot, to.right_foot, part),
        pelvis_yaw: mix_number(from.pelvis_yaw, to.pelvis_yaw, part),
        pelvis_roll: mix_number(from.pelvis_roll, to.pelvis_roll, part),
        pelvis_shift: mix_number(from.pelvis_shift, to.pelvis_shift, part),
        free: to.free.or(from.free),
        left_grip: to.left_grip.or(from.left_grip),
        right_grip: to.right_grip.or(from.right_grip),
    }
}
