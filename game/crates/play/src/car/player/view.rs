use shared::js::{cos, sin};
use shared::math::{Mat4, Vec3, clamp, wrap_angle};

use super::{DriverLook, PlayerCar};

/// Глаза водителя «Классики» от середины машины: вправо, вверх, назад.
pub const DRIVER_EYE: [f64; 3] = [-0.36, 1.165, 0.32];
/// Во сколько раз салон ближе для буфера глубины, чтобы его не резало улицей.
pub(crate) const DEPTH_SQUASH: f64 = 0.25;

/// Движение машины для сглаживания кадра: шар и матрица, вместе с которой он едет.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnMotion {
    pub center: Vec3,
    pub radius: f64,
    pub matrix: Mat4,
    /// Глубина салона сжата: картинка из глаз водителя.
    pub is_cabin: bool,
}

impl PlayerCar {
    /// Кузов в сцене вместе с уклоном и качкой.
    pub fn body_matrix(&self) -> Mat4 {
        let car = &self.state;
        let turned = Mat4::rotation_y(-car.heading) * Mat4::rotation_x(car.slope_pitch + car.pitch);
        (turned * Mat4::rotation_z(car.roll + car.slope_roll)).with_position(Vec3::new(car.x, car.ground + car.heave, -car.y))
    }

    /// Ставит глаза водителя: голову качает в повороте и при разгоне.
    pub(super) fn place_eye(&mut self) {
        let car = &self.state;
        let head = Vec3::new(
            DRIVER_EYE[0] + clamp(-car.yaw_rate * car.speed * 0.0035, -0.03, 0.03),
            DRIVER_EYE[1],
            DRIVER_EYE[2] + clamp(car.forward_acceleration * 0.006, -0.04, 0.025),
        );
        self.eye = self.body_matrix().transform_point(head);
    }

    /// Наклон камеры в салоне вместе с кузовом: вперёд и вбок.
    fn cabin_tilt(&self, look: DriverLook) -> [f64; 2] {
        let car = &self.state;
        let offset = wrap_angle(look.yaw - car.heading);
        let (pitch, roll) = (car.slope_pitch + car.pitch * 0.9, car.slope_roll + car.roll * 0.8);
        [pitch * cos(offset) + roll * sin(offset), roll * cos(offset) - pitch * sin(offset)]
    }

    /// Место камеры и её наклон. Снаружи камера едет за машиной, `dt` это время кадра.
    pub fn aim_camera(&mut self, look: DriverLook, dt: f64, is_inside_building: impl Fn(f64, f64) -> bool) -> (Vec3, [f64; 2]) {
        if self.car.camera.is_inside() {
            return (self.eye, self.cabin_tilt(look));
        }
        (self.car.camera.put(&self.state, look.yaw, look.pitch, dt, is_inside_building), [0.0; 2])
    }

    pub fn own_motion(&self) -> OwnMotion {
        let matrix = self.body_matrix();
        if self.car.camera.is_inside() {
            return OwnMotion { center: self.eye, radius: 0.34, matrix, is_cabin: true };
        }
        let center = Vec3::new(self.state.x, self.state.ground + 6.0, -self.state.y);
        OwnMotion { center, radius: 6.15, matrix, is_cabin: false }
    }
}
