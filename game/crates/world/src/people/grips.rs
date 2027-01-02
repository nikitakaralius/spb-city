use std::f64::consts::PI;

use shared::js::{cos, sin};
use shared::math::length3;
use shared::people::{Grip, GripRoot};

use super::mesh_builder::cross;

/// Хват от груди.
pub const fn chest_grip(hand_point: [f64; 3], finger_direction: [f64; 3], palm_normal: [f64; 3], elbow: [f64; 3]) -> Grip {
    Grip {
        hand_point,
        finger_direction,
        palm_normal,
        elbow_direction: Some(elbow),
        root: GripRoot::Chest,
        weight: None,
        intended_arm: None,
    }
}

/// Хват от стоп.
pub const fn feet_grip(hand_point: [f64; 3], finger_direction: [f64; 3], palm_normal: [f64; 3], elbow: [f64; 3]) -> Grip {
    Grip { root: GripRoot::Feet, ..chest_grip(hand_point, finger_direction, palm_normal, elbow) }
}

/// Тот же хват другой рукой.
pub fn mirrored(grip: &Grip) -> Grip {
    let flip = |[x, y, z]: [f64; 3]| [-x, y, z];
    Grip {
        hand_point: flip(grip.hand_point),
        finger_direction: flip(grip.finger_direction),
        palm_normal: flip(grip.palm_normal),
        elbow_direction: grip.elbow_direction.map(flip),
        intended_arm: None,
        ..*grip
    }
}

pub fn shifted(grip: &Grip, [dx, dy, dz]: [f64; 3]) -> Grip {
    let [x, y, z] = grip.hand_point;
    Grip { hand_point: [x + dx, y + dy, z + dz], ..*grip }
}

fn normalized(vector: [f64; 3]) -> [f64; 3] {
    let length = length3(vector[0], vector[1], vector[2]);
    vector.map(|part| part / length)
}

/// Хват предмета, повёрнутого лицом к точке, например телефона к глазам.
pub fn facing(position: [f64; 3], target: [f64; 3], elbow: [f64; 3]) -> Grip {
    let normal = normalized(std::array::from_fn(|i| target[i] - position[i]));
    let side = normalized(cross([0.0, 1.0, 0.0], normal));
    let up = cross(normal, side);
    let angle = 45.0 * PI / 180.0;
    chest_grip(position, std::array::from_fn(|i| up[i] * cos(angle) - side[i] * sin(angle)), normal, elbow)
}

pub const EYES: [f64; 3] = [0.0, 1.44, 0.02];

pub fn phone_reading() -> Grip {
    facing([-0.055, 1.25, 0.315], EYES, [-0.55, -1.0, -0.25])
}

pub fn phone_in_two_hands() -> Grip {
    facing([-0.03, 1.27, 0.3], EYES, [-0.6, -1.0, -0.2])
}

pub fn camera_right() -> Grip {
    facing([-0.02, 1.6, 0.4], [0.0, 1.66, 0.0], [-0.7, -1.0, 0.1])
}

/// Рука вдоль тела держит предмет или чужую руку.
pub const fn handle(x: f64, y: f64) -> Grip {
    feet_grip([x, y, 0.03], [-0.12, -1.0, 0.1], [-1.0, 0.12, 0.0], [-0.3, -0.3, -1.0])
}

pub const PHONE_THUMB: Grip = chest_grip([0.025, 1.222, 0.272], [-0.85, 0.45, 0.25], [-0.1, 0.55, -0.8], [0.6, -1.0, -0.2]);
pub const CAMERA_LEFT: Grip = chest_grip([0.055, 1.555, 0.385], [-0.8, 0.55, 0.05], [-0.15, 0.15, -1.0], [0.7, -1.0, 0.1]);
pub const POCKET: Grip = chest_grip([-0.138, 0.862, 0.03], [0.32, -0.92, 0.02], [1.0, 0.3, 0.1], [-0.75, -0.35, -1.0]);
pub const JACKET_POCKET: Grip = chest_grip([-0.08, 0.995, 0.048], [0.75, -0.55, -0.08], [0.08, 0.05, -1.0], [-0.75, -0.45, -1.0]);
pub const STRAP: Grip = chest_grip([-0.128, 1.285, 0.178], [0.8, 0.6, -0.02], [0.1, -0.08, -1.0], [-0.35, -1.0, -0.05]);
pub const PRAM_BAR: Grip = feet_grip([-0.15, 1.005, 0.382], [0.1, -0.34, 1.0], [0.0, -1.0, -0.34], [-0.7, -1.0, -0.5]);
pub const UMBRELLA: Grip = feet_grip([-0.14, 1.175, 0.185], [0.42, 0.058, 0.9], [0.89, -0.16, -0.41], [-0.5, -1.0, -0.5]);
pub const LAP: Grip = feet_grip([-0.135, 0.655, 0.335], [0.22, -0.16, 1.0], [0.0, -1.0, -0.16], [-0.8, -0.4, -0.6]);
pub const KNEE: Grip = feet_grip([-0.045, 0.64, 0.47], [0.62, -0.45, 0.66], [0.35, -0.6, -0.7], [-1.0, -0.35, -0.2]);
pub const CROSSED_RIGHT: Grip = chest_grip([0.105, 1.225, 0.19], [0.92, 0.2, -0.34], [-0.3, -0.05, -0.95], [-0.75, -1.0, 0.3]);
pub const CROSSED_LEFT: Grip = chest_grip([-0.115, 1.265, 0.165], [-0.9, 0.05, -0.42], [0.4, 0.1, -0.9], [0.75, -1.0, 0.28]);
pub const CART: Grip = feet_grip([0.22, 0.885, -0.15], [0.05, -1.0, -0.1], [0.0, 0.1, -1.0], [0.6, 0.1, -1.0]);
