use shared::js::{max, min};
use shared::math::{Euler, EulerOrder, Mat4, Vec3, clamp};
use shared::people::{Grip, GripRoot, Pose};

use super::arm_reach::{BONE_COUNT, Bones, DEGREE, HIP, NECK, Side, WAIST, reach};
use super::poses::RELAXED;

/// Рост, под который снята сетка.
pub const MODEL_HEIGHT: f64 = 1.84;

/// Добавляет матрице поворот вокруг точки: наклон, курс и крен в градусах.
fn turn_around(matrix: Mat4, [x, y, z]: [f64; 3], pitch: f64, yaw: f64, roll: f64) -> Mat4 {
    let turn = Mat4::from(Euler::new(pitch * DEGREE, yaw * DEGREE, roll * DEGREE, EulerOrder::YXZ));
    matrix * Mat4::translation(x, y, z) * turn * Mat4::translation(-x, -y, -z)
}

/// Нога человека: кости и суставы.
struct Leg {
    side: Side,
    thigh_bone: usize,
    foot_bone: usize,
}

const LEGS: [Leg; 2] = [Leg { side: Side::Left, thigh_bone: 7, foot_bone: 11 }, Leg { side: Side::Right, thigh_bone: 9, foot_bone: 12 }];

/// Человек в мире: место, поза и кости.
#[derive(Clone, Debug)]
pub struct Figure {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Курс в градусах.
    pub heading: f64,
    /// Курс считается в обратную сторону.
    pub is_heading_reversed: bool,
    pub height_scale: f64,
    /// Голова 2, кисти 13 и 14, стопы 11 и 12.
    pub bones: Bones,
    /// На сколько рука не дотянулась до хвата.
    pub miss: f64,
}

impl Figure {
    pub fn new(x: f64, y: f64, z: f64, height: f64) -> Self {
        let mut figure = Self {
            x,
            y,
            z,
            heading: 0.0,
            is_heading_reversed: false,
            height_scale: height / MODEL_HEIGHT,
            bones: [Mat4::IDENTITY; BONE_COUNT],
            miss: 0.0,
        };
        figure.pose(&RELAXED);
        figure
    }

    /// Рост, когда он не задан.
    pub const fn usual_height(is_female: bool) -> f64 {
        if is_female { 1.66 } else { 1.77 }
    }

    fn placed(&self, dy: f64) -> Mat4 {
        let sign = if self.is_heading_reversed { -1.0 } else { 1.0 };
        let scale = self.height_scale;
        Mat4::translation(self.x, self.y + dy * scale, self.z)
            * Mat4::rotation_y(-self.heading * sign * DEGREE)
            * Mat4::scaling(scale, scale, scale)
    }

    /// Ставит человека в позу: считает матрицы всех костей.
    pub fn pose(&mut self, pose: &Pose) {
        let dy = pose.dy.unwrap_or(0.0);
        let tilt = pose.tilt.unwrap_or(0.0);
        let [twist, roll, shift] = [pose.pelvis_yaw, pose.pelvis_roll, pose.pelvis_shift].map(|angle| angle.unwrap_or(0.0));
        let torso = pose.torso.unwrap_or([0.0; 3]);
        let head = pose.head.unwrap_or([0.0; 3]);
        let left_arm = pose.left_arm.unwrap_or([4.0, 6.0, 0.0]);
        let right_arm = pose.right_arm.unwrap_or([4.0, 6.0, 0.0]);

        let mut root = turn_around(self.placed(dy), [0.0; 3], tilt, 0.0, pose.roll.unwrap_or(0.0));
        if shift != 0.0 {
            root = root * Mat4::translation(shift, 0.0, 0.0);
        }
        if twist != 0.0 || roll != 0.0 {
            root = turn_around(root, HIP, 0.0, twist, roll);
        }
        let chest = turn_around(root, WAIST, torso[0], -torso[1] - twist, torso[2] - roll);
        self.bones[0] = root;
        self.bones[1] = chest;
        self.bones[2] = turn_around(chest, NECK, head[0], -head[1], head[2]);
        for (side, arm, elbow) in [(Side::Left, left_arm, pose.left_elbow), (Side::Right, right_arm, pose.right_elbow)] {
            let sign = side.sign();
            let upper_arm = turn_around(chest, side.shoulder(), -arm[0], arm[2] * sign, arm[1] * sign);
            let forearm = turn_around(upper_arm, side.elbow(), -elbow.unwrap_or(12.0), 0.0, 0.0);
            self.bones[side.upper_arm_bone()] = upper_arm;
            self.bones[side.upper_arm_bone() + 1] = forearm;
        }
        let is_free = pose.free.unwrap_or(false);
        let angles = [(pose.left_leg, pose.left_knee, pose.left_foot), (pose.right_leg, pose.right_knee, pose.right_foot)];
        for (leg, (angles, knee, foot)) in LEGS.iter().zip(angles) {
            let (side, [raise, spread], knee) = (leg.side, angles.unwrap_or([0.0, 2.0]), knee.unwrap_or(2.0));
            let thigh = turn_around(root, side.place([0.092, 0.92, 0.0]), -raise, -twist, spread * side.sign() - roll);
            let shin = turn_around(thigh, side.place([0.095, 0.5, 0.005]), knee, 0.0, 0.0);
            let level = clamp(raise - knee - if is_free { 0.0 } else { tilt } - foot.unwrap_or(0.0), -38.0, 42.0);
            self.bones[leg.thigh_bone] = thigh;
            self.bones[leg.thigh_bone + 1] = shin;
            self.bones[leg.foot_bone] = turn_around(shin, side.place([0.097, 0.09, -0.012]), level, 0.0, 0.0);
        }
        if !is_free {
            self.stand_on_ground(dy);
        }
        self.bones[13] = self.bones[4];
        self.bones[14] = self.bones[6];
        self.hold_grips(pose, left_arm, right_arm);
    }

    /// Поднимает человека так, чтобы нижняя точка стоп легла на землю.
    fn stand_on_ground(&mut self, dy: f64) {
        let mut lowest = 1_000_000_000.0;
        for leg in &LEGS {
            let point = |bone: usize, place: [f64; 3]| self.bones[bone].transform_point(Vec3::from_slice(&leg.side.place(place))).y;
            lowest = min(lowest, point(leg.foot_bone, [0.1, 0.0, -0.07]));
            lowest = min(lowest, point(leg.foot_bone, [0.1, 0.0, 0.18]));
            lowest = min(lowest, point(leg.thigh_bone + 1, [0.095, 0.5, 0.06]) - 0.02);
        }
        let lift = self.y + dy * self.height_scale - lowest;
        for bone in &mut self.bones {
            bone.elements[13] += lift;
        }
    }

    fn hold_grips(&mut self, pose: &Pose, left_arm: [f64; 3], right_arm: [f64; 3]) {
        let fits = |grip: &Grip, arm: [f64; 3]| grip.intended_arm.is_none_or(|intended| intended == arm);
        let left = pose.left_grip.filter(|grip| fits(grip, left_arm));
        let right = pose.right_grip.filter(|grip| fits(grip, right_arm));
        if left.is_none() && right.is_none() {
            return;
        }
        let from_feet = self.placed(0.0).inverse() * self.bones[1];
        let from_hip = self.bones[0].inverse() * self.bones[1];
        self.miss = 0.0;
        for (side, grip) in [(Side::Left, left), (Side::Right, right)] {
            if let Some(grip) = grip {
                let space = if grip.root == GripRoot::Hip { &from_hip } else { &from_feet };
                self.miss = max(self.miss, reach(&mut self.bones, side, &grip, space));
            }
        }
    }

    /// Точка в кулаке.
    pub fn hand(&self, side: Side) -> Vec3 {
        self.bones[side.hand_bone()].transform_point(Vec3::from_slice(&side.place([0.226, 0.83, 0.03])))
    }

    pub fn head(&self) -> Vec3 {
        self.bones[2].transform_point(Vec3::new(0.0, 1.7, 0.0))
    }
}
