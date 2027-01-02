use shared::js;
use shared::math::Vec3;

use super::mesh::{Bar, MeshBuilder, Rgb};
use crate::weapon::catalog::v;

const SKIN: Rgb = [0.62, 0.38, 0.27];
const SLEEVE: Rgb = [0.05, 0.075, 0.12];

/// Кто держит: рисует руку в осях оружия.
pub type Hand = fn(&mut MeshBuilder);

fn arm(to: &mut MeshBuilder, hand: Vec3, elbow: Vec3) {
    let delta = elbow - hand;
    let length = js::hypot(&delta.to_array());
    let yaw = js::atan2(delta.x, delta.z);
    let pitch = -js::asin(delta.y / length);
    let part = |share: f64, size: Vec3, color: Rgb| Bar::new(hand.lerp(elbow, share), size, color).bevel(0.3).pitch(pitch).yaw(yaw);
    to.bar(part(0.2, v(0.05, 0.055, length * 0.4), SKIN));
    to.bar(part(0.68, v(0.085, 0.09, length * 0.72), SLEEVE));
}

fn support_hand(to: &mut MeshBuilder, Vec3 { x, y, z }: Vec3, width: f64) {
    to.bar(Bar::new(v(x, y - 0.012, z), v(width, 0.034, 0.085), SKIN).bevel(0.35));
    for i in 0..4 {
        to.bar(Bar::new(v(x + width * 0.52, y + 0.014, z - 0.031 + f64::from(i) * 0.021), v(0.015, 0.05, 0.018), SKIN).bevel(0.35));
    }
    to.bar(Bar::new(v(x - width * 0.5, y + 0.016, z + 0.012), v(0.017, 0.05, 0.022), SKIN).bevel(0.35));
}

/// Под этой планкой нарисована открытая рука.
pub const OPEN_HAND_GRIP: Vec3 = v(0.0, -0.004, -0.17);

/// Левая рука держит цевьё снизу: рукояти под ним нет.
pub fn open(to: &mut MeshBuilder) {
    support_hand(to, v(0.0, -0.004, -0.165), 0.041);
    arm(to, v(-0.012, -0.022, -0.14), v(-0.19, -0.29, 0.2));
}

pub fn pistol_right(to: &mut MeshBuilder) {
    to.bar(Bar::new(v(0.004, -0.045, 0.045), v(0.044, 0.066, 0.056), SKIN).bevel(0.3).pitch(-0.3));
    for i in (0..3).map(f64::from) {
        to.bar(Bar::new(v(-0.01, -0.024 - i * 0.019, 0.012 + i * 0.006), v(0.044, 0.017, 0.022), SKIN).bevel(0.35));
    }
    to.bar(Bar::new(v(0.019, -0.003, -0.002), v(0.013, 0.015, 0.07), SKIN).bevel(0.35));
    arm(to, v(0.008, -0.056, 0.065), v(0.09, -0.22, 0.39));
}

pub fn pistol_left(to: &mut MeshBuilder) {
    support_hand(to, v(-0.004, -0.1, 0.06), 0.046);
    arm(to, v(-0.012, -0.117, 0.075), v(-0.16, -0.35, 0.33));
}

pub fn rifle_right(to: &mut MeshBuilder) {
    to.bar(Bar::new(v(0.004, -0.075, 0.105), v(0.05, 0.075, 0.06), SKIN).bevel(0.3).pitch(-0.3));
    to.bar(Bar::new(v(0.024, -0.036, 0.055), v(0.014, 0.016, 0.08), SKIN).bevel(0.35));
    arm(to, v(0.01, -0.085, 0.12), v(0.12, -0.25, 0.42));
}

pub fn rifle_left(to: &mut MeshBuilder) {
    for i in (0..3).map(f64::from) {
        to.bar(Bar::new(v(0.001, -0.02 - i * 0.019, -0.172), v(0.044, 0.017, 0.05), SKIN).bevel(0.35));
    }
    to.bar(Bar::new(v(-0.021, -0.014, -0.155), v(0.018, 0.045, 0.03), SKIN).bevel(0.35).pitch(0.3));
    arm(to, v(-0.012, -0.045, -0.145), v(-0.19, -0.3, 0.2));
}

pub fn shotgun_right(to: &mut MeshBuilder) {
    to.bar(Bar::new(v(0.004, -0.02, 0.235), v(0.052, 0.066, 0.07), SKIN).bevel(0.3).pitch(0.45));
    to.bar(Bar::new(v(0.025, -0.012, 0.165), v(0.014, 0.016, 0.085), SKIN).bevel(0.35));
    arm(to, v(0.01, -0.035, 0.26), v(0.12, -0.22, 0.52));
}

pub fn shotgun_left(to: &mut MeshBuilder) {
    support_hand(to, v(0.0, -0.022, -0.17), 0.052);
    arm(to, v(-0.016, -0.04, -0.145), v(-0.2, -0.29, 0.2));
}
