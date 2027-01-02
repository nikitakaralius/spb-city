use std::f64::consts::PI;

use shared::js::{exp, max, pow, sin};
use shared::math::{clamp, lerp};
use shared::motion::smooth;
use shared::people::Pose;

const BUCKLE: f64 = 0.3;
const DROP_FROM: f64 = 0.12;
const DROP_TO: f64 = 0.72;
const LIES: f64 = 0.13;

struct Lying {
    left_arm: [f64; 3],
    right_arm: [f64; 3],
    left_elbow: f64,
    right_elbow: f64,
    left_leg: [f64; 2],
    right_leg: [f64; 2],
    left_knee: f64,
    right_knee: f64,
    torso: [f64; 3],
    head: [f64; 3],
}

/// Как лежат: у каждого по-своему.
const LYING: [Lying; 3] = [
    Lying {
        left_arm: [35.0, 58.0, 0.0],
        right_arm: [-8.0, 40.0, 0.0],
        left_elbow: 48.0,
        right_elbow: 22.0,
        left_leg: [22.0, 12.0],
        right_leg: [-4.0, 8.0],
        left_knee: 46.0,
        right_knee: 12.0,
        torso: [0.0, 10.0, 4.0],
        head: [-6.0, 28.0, 0.0],
    },
    Lying {
        left_arm: [8.0, 30.0, 0.0],
        right_arm: [70.0, 62.0, 0.0],
        left_elbow: 30.0,
        right_elbow: 64.0,
        left_leg: [2.0, 14.0],
        right_leg: [30.0, 16.0],
        left_knee: 8.0,
        right_knee: 62.0,
        torso: [4.0, -12.0, -5.0],
        head: [4.0, -34.0, 0.0],
    },
    Lying {
        left_arm: [120.0, 40.0, 0.0],
        right_arm: [14.0, 52.0, 0.0],
        left_elbow: 34.0,
        right_elbow: 40.0,
        left_leg: [-2.0, 10.0],
        right_leg: [6.0, 12.0],
        left_knee: 16.0,
        right_knee: 26.0,
        torso: [-3.0, 6.0, 0.0],
        head: [0.0, 14.0, 0.0],
    },
];

/// Падает убитый: подгибаются колени, тело валится и чуть отскакивает. `sign`: 1 вперёд, -1 назад.
pub fn death_pose(age: f64, id: u32, sign: f64) -> Pose {
    let lying = &LYING[id as usize % LYING.len()];
    let buckle = sin(PI * clamp(age / (BUCKLE * 2.0), 0.0, 1.0));
    let down = pow(clamp((age - DROP_FROM) / (DROP_TO - DROP_FROM), 0.0, 1.0), 1.9);
    let after = max(0.0, age - DROP_TO);
    let bounce = sin(after * 17.0) * exp(-after * 9.0) * 5.0;
    let loose = smooth(clamp(age / DROP_TO, 0.0, 1.0));
    let side = |angles: [f64; 3], start: [f64; 3]| Some(std::array::from_fn(|i| lerp(start[i], angles[i], loose)));
    let leg = |angles: [f64; 2], bend: f64| Some([lerp(0.0, angles[0], loose) + bend * buckle, lerp(5.0, angles[1], loose)]);
    Pose {
        free: Some(true),
        tilt: Some(sign * (90.0 * down - bounce)),
        roll: Some(if id % 2 == 1 { 9.0 } else { -9.0 } * loose * (1.0 - down)),
        dy: Some(lerp(0.0, LIES, down) - 0.2 * buckle * (1.0 - down)),
        torso: side(lying.torso, [22.0 * buckle, 0.0, 0.0]),
        head: side(lying.head, [24.0, 0.0, 0.0]),
        left_arm: side(lying.left_arm, [46.0, 12.0, 0.0]),
        right_arm: side(lying.right_arm, [38.0, 12.0, 0.0]),
        left_elbow: Some(lerp(70.0, lying.left_elbow, loose)),
        right_elbow: Some(lerp(70.0, lying.right_elbow, loose)),
        left_leg: leg(lying.left_leg, 38.0),
        right_leg: leg(lying.right_leg, 30.0),
        left_knee: Some(lerp(6.0, lying.left_knee, loose) + 72.0 * buckle),
        right_knee: Some(lerp(6.0, lying.right_knee, loose) + 60.0 * buckle),
        ..Pose::default()
    }
}
