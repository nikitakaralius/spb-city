use std::f64::consts::PI;

use shared::js;
use shared::math::Vec3;

use super::Bird;
use crate::physics::loose::slots::SlotMesh;

impl Bird {
    /// Ставит тушку и крылья; `wing_open` 0 сложены, 1 раскрыты.
    pub(super) fn pose(&self, wing_open: f64, mesh: &mut SlotMesh) {
        let size = self.species.size();
        let turn = |angle: f64| (js::cos(angle), js::sin(angle));
        let ((cos_yaw, sin_yaw), (cos_pitch, sin_pitch), (cos_roll, sin_roll)) =
            (turn(PI - self.heading), turn(-self.pitch), turn(self.roll));
        let m = [
            cos_yaw * cos_roll + sin_yaw * sin_pitch * sin_roll,
            -cos_yaw * sin_roll + sin_yaw * sin_pitch * cos_roll,
            sin_yaw * cos_pitch,
            cos_pitch * sin_roll,
            cos_pitch * cos_roll,
            -sin_pitch,
            -sin_yaw * cos_roll + cos_yaw * sin_pitch * sin_roll,
            sin_yaw * sin_roll + cos_yaw * sin_pitch * cos_roll,
            cos_yaw * cos_pitch,
        ];
        let place = Vec3::new(self.at[0], self.height + 0.085 * size, -self.at[1]);
        mesh.set(self.first_slot, &m, place);
        let flap = if wing_open > 0.02 { (js::sin(self.flap_phase) * 0.95 * self.flap_strength + 0.22) * wing_open } else { 0.0 };
        let fold = 1.0 - wing_open;
        let shrink = 1.0 - 0.42 * fold;
        for (slot, side) in [(1, -1.0), (2, 1.0)] {
            let (cos_flap, sin_flap) = (js::cos(flap), js::sin(flap) * side);
            let (cos_fold, sin_fold) = turn(fold * 1.35 * side);
            let shoulder = [side * 0.028 * size, 0.025 * size, 0.02 * size * (1.0 + fold)];
            let w = [
                [cos_flap * cos_fold * shrink, -sin_flap, cos_flap * sin_fold * shrink],
                [sin_flap * cos_fold * shrink, cos_flap, sin_flap * sin_fold * shrink],
                [-sin_fold * shrink, 0.0, cos_fold * shrink],
            ];
            let mut wing = [0.0; 9];
            let mut offset = [0.0; 3];
            for row in 0..3 {
                let [a, b, c] = [m[row * 3], m[row * 3 + 1], m[row * 3 + 2]];
                wing[row * 3] = a * w[0][0] + b * w[1][0] + c * w[2][0];
                wing[row * 3 + 1] = a * w[0][1] + b * w[1][1];
                wing[row * 3 + 2] = a * w[0][2] + b * w[1][2] + c * w[2][2];
                offset[row] = place.to_array()[row] + a * shoulder[0] + b * shoulder[1] + c * shoulder[2];
            }
            mesh.set(self.first_slot + slot, &wing, Vec3::from_slice(&offset));
        }
    }
}
