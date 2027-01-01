//! Камера и поле зрения.

use glam::{Mat4, Vec3, Vec4, Vec4Swizzles};

#[derive(Clone, Copy)]
pub struct View {
    /// матрица в осях WebGL: глубина от -1 до 1, как ждут шейдеры игры
    pub matrix: Mat4,
    pub eye: Vec3,
}

impl View {
    /// `yaw` по часовой стрелке от севера, `pitch` вверх, в радианах.
    pub fn from_angles(eye: Vec3, yaw: f32, pitch: f32, aspect: f32) -> Self {
        let turn = Mat4::from_rotation_y(-yaw) * Mat4::from_rotation_x(pitch);
        let world = Mat4::from_translation(eye) * turn;
        Self { matrix: perspective(52., aspect, 0.12, 14000.) * world.inverse(), eye }
    }
}

fn perspective(degrees: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let scale = 1. / (degrees.to_radians() / 2.).tan();
    Mat4::from_cols(
        Vec4::new(scale / aspect, 0., 0., 0.),
        Vec4::new(0., scale, 0., 0.),
        Vec4::new(0., 0., (far + near) / (near - far), -1.),
        Vec4::new(0., 0., 2. * far * near / (near - far), 0.),
    )
}

pub fn orthographic(half: f32, near: f32, far: f32) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(1. / half, 0., 0., 0.),
        Vec4::new(0., 1. / half, 0., 0.),
        Vec4::new(0., 0., -2. / (far - near), 0.),
        Vec4::new(0., 0., -(far + near) / (far - near), 1.),
    )
}

#[derive(Clone, Copy)]
pub struct Frustum(pub [Vec4; 6]);

impl Frustum {
    pub fn new(matrix: Mat4) -> Self {
        let rows = matrix.transpose();
        let (x, y, z, w) = (rows.x_axis, rows.y_axis, rows.z_axis, rows.w_axis);
        Self([w + x, w - x, w + y, w - y, w + z, w - z].map(|plane| plane / plane.xyz().length()))
    }

    pub fn sees(&self, center: Vec3, half: Vec3) -> bool {
        self.0.iter().all(|plane| plane.xyz().dot(center) + plane.w + plane.xyz().abs().dot(half) >= 0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looking_north() -> Frustum {
        Frustum::new(View::from_angles(Vec3::new(0., 2., 0.), 0., 0., 1.5).matrix)
    }

    #[test]
    fn sees_box_ahead_is_visible() {
        let visible = looking_north().sees(Vec3::new(0., 2., -50.), Vec3::ONE);

        assert!(visible);
    }

    #[test]
    fn sees_box_behind_is_hidden() {
        let visible = looking_north().sees(Vec3::new(0., 2., 50.), Vec3::ONE);

        assert!(!visible);
    }

    #[test]
    fn sees_big_box_around_eye_is_visible() {
        let visible = looking_north().sees(Vec3::new(0., 0., 20.), Vec3::splat(40.));

        assert!(visible);
    }

    #[test]
    fn from_angles_right_turn_looks_east() {
        let view = View::from_angles(Vec3::ZERO, std::f32::consts::FRAC_PI_2, 0., 1.);

        let clip = view.matrix * Vec4::new(10., 0., 0., 1.);

        assert!(clip.w > 9.9 && clip.x.abs() < 1e-3);
    }
}
