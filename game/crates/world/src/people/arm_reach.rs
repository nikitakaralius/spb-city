use std::f64::consts::PI;

use shared::js::{atan2, max, or};
use shared::math::{Mat4, Vec3, clamp, length2, length3, lerp};
use shared::people::{Grip, GripRoot};

use super::mesh_builder::cross;

pub const BONE_COUNT: usize = 15;
pub type Bones = [Mat4; BONE_COUNT];
type Point = [f64; 3];

pub const HIP: Point = [0.0, 0.93, 0.0];
pub const WAIST: Point = [0.0, 1.0, 0.0];
pub const NECK: Point = [0.0, 1.5, 0.0];
const SHOULDER: Point = [0.2, 1.44, 0.0];
const ELBOW: Point = [0.225, 1.15, 0.0];
const WRIST: Point = [0.231, 0.915, 0.005];
const PALM: Point = [0.206, 0.815, 0.018];

/// Левая сторона тела лежит по плюсу x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub const fn sign(self) -> f64 {
        match self {
            Self::Left => 1.0,
            Self::Right => -1.0,
        }
    }

    /// Точка левой стороны, перенесённая на эту.
    pub fn place(self, [x, y, z]: Point) -> Point {
        [x * self.sign(), y, z]
    }

    pub fn shoulder(self) -> Point {
        self.place(SHOULDER)
    }

    pub fn elbow(self) -> Point {
        self.place(ELBOW)
    }

    /// Кость плеча; за ней предплечье.
    pub const fn upper_arm_bone(self) -> usize {
        match self {
            Self::Left => 3,
            Self::Right => 5,
        }
    }

    pub const fn hand_bone(self) -> usize {
        match self {
            Self::Left => 13,
            Self::Right => 14,
        }
    }
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalized(vector: Point) -> Point {
    let length = or(length3(vector[0], vector[1], vector[2]), 1.0);
    vector.map(|part| part / length)
}

fn difference(to: Point, from: Point) -> Point {
    std::array::from_fn(|i| to[i] - from[i])
}

fn rejected(vector: Point, axis: Point) -> Point {
    let projection = dot(vector, axis);
    normalized(std::array::from_fn(|i| vector[i] - axis[i] * projection))
}

/// Матрица, переводящая одну пару осей и точку в другую.
fn frame_between(from: [Point; 2], to: [Point; 2], from_point: Point, to_point: Point) -> Mat4 {
    let frame = |[primary, secondary]: [Point; 2]| {
        let secondary = rejected(secondary, primary);
        [primary, secondary, cross(primary, secondary)]
    };
    let (from, to) = (frame(from), frame(to));
    let element = |row: usize, column: usize| to[0][row] * from[0][column] + to[1][row] * from[1][column] + to[2][row] * from[2][column];
    let row = |row: usize| {
        let shift = to_point[row] - element(row, 0) * from_point[0] - element(row, 1) * from_point[1] - element(row, 2) * from_point[2];
        [element(row, 0), element(row, 1), element(row, 2), shift]
    };
    Mat4::from_rows([row(0), row(1), row(2), [0.0, 0.0, 0.0, 1.0]])
}

/// Доводит руку до точки хвата. Отдаёт, на сколько метров она не дотянулась.
pub fn reach(bones: &mut Bones, side: Side, grip: &Grip, body_space: &Mat4) -> f64 {
    let (sign, shoulder, rest_elbow, rest_wrist, rest_palm) =
        (side.sign(), side.shoulder(), side.elbow(), side.place(WRIST), side.place(PALM));
    let upper_arm_length = length2(0.025, 0.29);
    let forearm_length = length3(0.006, 0.235, 0.005);
    let to_body = (grip.root != GripRoot::Chest).then(|| body_space.inverse().elements);
    let in_body = |vector: Point, shift: f64| match to_body {
        None => vector,
        Some(inverse) => std::array::from_fn(|i| {
            inverse[i] * vector[0]
                + inverse[i + 4] * vector[1]
                + inverse[i + 8] * vector[2]
                + if shift > 0.0 { inverse[i + 12] } else { 0.0 }
        }),
    };
    let target = in_body(grip.hand_point, 1.0);
    let fingers = normalized(in_body(grip.finger_direction, 0.0));
    let palm = rejected(in_body(grip.palm_normal, 0.0), fingers);
    let mut hand = frame_between([[0.0, -1.0, 0.0], [-sign, 0.0, 0.0]], [fingers, palm], rest_palm, target);
    let wrist_target: Point = std::array::from_fn(|i| {
        hand.elements[i] * rest_wrist[0]
            + hand.elements[i + 4] * rest_wrist[1]
            + hand.elements[i + 8] * rest_wrist[2]
            + hand.elements[i + 12]
    });
    let to_wrist = difference(wrist_target, shoulder);
    let distance = length3(to_wrist[0], to_wrist[1], to_wrist[2]);
    let reached = clamp(distance, 0.09, upper_arm_length + forearm_length - 0.003);
    let direction = normalized(to_wrist);
    let miss = (distance - reached).abs();
    let along = (upper_arm_length * upper_arm_length - forearm_length * forearm_length + reached * reached) / (2.0 * reached);
    let elbow_hint = grip.elbow_direction.map_or([sign * 0.35, -1.0, -0.35], |direction| in_body(direction, 0.0));
    let pole = rejected(elbow_hint, direction);
    let across = max(0.0, upper_arm_length * upper_arm_length - along * along).sqrt();
    let elbow: Point = std::array::from_fn(|i| shoulder[i] + direction[i] * along + pole[i] * across);
    let wrist: Point = std::array::from_fn(|i| shoulder[i] + direction[i] * reached);
    if miss > 0.0001 {
        for i in 0..3 {
            hand.elements[12 + i] += wrist[i] - wrist_target[i];
        }
    }
    let upper_direction = normalized(difference(elbow, shoulder));
    let forearm_direction = normalized(difference(wrist, elbow));
    let bend = cross(upper_direction, forearm_direction);
    let bend = if length3(bend[0], bend[1], bend[2]) < 0.02 { rejected([-1.0, 0.0, 0.0], upper_direction) } else { normalized(bend) };
    let rest_upper = normalized([rest_elbow[0] - shoulder[0], rest_elbow[1] - shoulder[1], 0.0]);
    let rest_forearm = normalized([rest_wrist[0] - rest_elbow[0], rest_wrist[1] - rest_elbow[1], rest_wrist[2]]);
    let rest_bend = [-1.0, 0.0, 0.0];
    let upper_arm = frame_between([rest_upper, rest_bend], [upper_direction, bend], shoulder, shoulder);
    let forearm = frame_between([rest_forearm, rest_bend], [forearm_direction, bend], rest_elbow, elbow);
    let side_of = |matrix: &Mat4| rejected([0, 1, 2].map(|i| -sign * matrix.elements[i]), forearm_direction);
    let (forearm_side, hand_side) = (side_of(&forearm), side_of(&hand));
    let twist = atan2(dot(cross(forearm_side, hand_side), forearm_direction), dot(forearm_side, hand_side));
    let [x, y, z] = elbow;
    let turn = Mat4::rotation_axis(Vec3::from_slice(&forearm_direction), twist * 0.5);
    let forearm = Mat4::translation(x, y, z) * (turn * (Mat4::translation(-x, -y, -z) * forearm));

    let chest = bones[1];
    let weight = grip.weight.unwrap_or(1.0);
    for (bone, solved) in [(side.upper_arm_bone(), upper_arm), (side.upper_arm_bone() + 1, forearm), (side.hand_bone(), hand)] {
        let goal = chest * solved;
        if weight >= 0.999 {
            bones[bone] = goal;
        } else {
            for (current, goal) in bones[bone].elements.iter_mut().zip(goal.elements) {
                *current = lerp(*current, goal, weight);
            }
        }
    }
    miss
}

pub const DEGREE: f64 = PI / 180.0;
