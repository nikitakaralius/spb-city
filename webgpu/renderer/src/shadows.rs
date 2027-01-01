//! Три карты теней вокруг камеры: вблизи, средняя и дальняя.

use crate::view::orthographic;
use glam::{Mat3, Mat4, Vec3};

pub const MAP_SIZE: u32 = 2048;

/// Насколько может уйти середина карты, доля её половины, прежде чем карту перерисуют.
const DRIFT: [f32; 3] = [0.16, 0.1, 0.08];

#[derive(Clone, Copy, PartialEq)]
pub struct Cascade {
    pub matrix: Mat4,
    center: Vec3,
    half: f32,
}

impl Cascade {
    fn around(index: usize, center: Vec3, half: f32, sun: Vec3) -> Self {
        let (near, far) = if index == 0 { (600., 1900.) } else { (1., 3200.) };
        let turn = facing(sun);
        // середину держим на сетке клеток, иначе край тени дрожит при ходьбе
        let texel = 2. * half / MAP_SIZE as f32;
        let mut snapped = turn.transform_point3(center);
        snapped.x = (snapped.x / texel).round() * texel;
        snapped.y = (snapped.y / texel).round() * texel;
        let back = Mat4::from_translation(-Vec3::new(snapped.x, snapped.y, snapped.z + 1500.));
        Self { matrix: orthographic(half, near, far) * back * turn, center, half }
    }

    /// Из мира в карту: x и y от 0 до 1, строка 0 сверху, глубина от 0 до 1.
    pub fn lookup(&self) -> Mat4 {
        Mat4::from_translation(Vec3::splat(0.5)) * Mat4::from_scale(Vec3::new(0.5, -0.5, 0.5)) * self.matrix
    }
}

/// Поворот мира в оси камеры, которая смотрит от солнца.
fn facing(sun: Vec3) -> Mat4 {
    let right = Vec3::Y.cross(sun).normalize();
    Mat4::from_mat3(Mat3::from_cols(right, sun.cross(right), sun).transpose())
}

pub fn wanted(eye: Vec3, height: f32, yaw: f32, sun: Vec3) -> [Cascade; 3] {
    let halves = if height > 150. { [90., 420., 2600.] } else { [32., 150., 850.] };
    let ahead = Vec3::new(yaw.sin(), 0., -yaw.cos());
    let ground = Vec3::new(eye.x, (height.min(40.) * 0.3).max(0.), eye.z);
    std::array::from_fn(|i| Cascade::around(i, ground + ahead * halves[i] * 0.62, halves[i], sun))
}

/// Пора ли перерисовать карту.
pub fn is_stale(index: usize, drawn: Option<&Cascade>, wanted: &Cascade) -> bool {
    drawn.is_none_or(|drawn| drawn.half != wanted.half || drawn.center.distance(wanted.center) / wanted.half > DRIFT[index])
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUN: Vec3 = Vec3::new(-0.3277, 0.5446, 0.7720);

    #[test]
    fn lookup_center_of_cascade_lands_in_the_middle() {
        let cascade = Cascade::around(1, Vec3::new(300., 1., -349.), 150., SUN);

        let place = cascade.lookup().transform_point3(Vec3::new(300., 1., -349.));

        assert!((place - Vec3::new(0.5, 0.5, 0.4686)).length() < 0.01, "{place}");
    }

    #[test]
    fn is_stale_small_step_keeps_the_map() {
        let drawn = Cascade::around(1, Vec3::ZERO, 150., SUN);

        let stale = is_stale(1, Some(&drawn), &Cascade::around(1, Vec3::X * 10., 150., SUN));

        assert!(!stale);
    }

    #[test]
    fn is_stale_long_way_asks_for_a_new_map() {
        let drawn = Cascade::around(1, Vec3::ZERO, 150., SUN);

        let stale = is_stale(1, Some(&drawn), &Cascade::around(1, Vec3::X * 20., 150., SUN));

        assert!(stale);
    }
}
