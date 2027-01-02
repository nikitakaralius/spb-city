use shared::math::Vec3;
use shared::view::CameraMatrices;

use crate::weapon::projection::Size;

/// Прямоугольник в мире: левый верхний угол и на сколько сдвигает одна точка вправо и вниз.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub corner: Vec3,
    pub right: Vec3,
    pub down: Vec3,
}

/// Матрица 4 на 4 по столбцам, с которой картинка меню лежит в мире как настоящий щит: с перспективой и на своём месте.
pub fn matrix_of(camera: &CameraMatrices, Plane { corner, right, down }: &Plane, Size { width, height }: Size) -> [f64; 16] {
    let p = &camera.projection.elements;
    let see = |vector: Vec3| {
        let Vec3 { x, y, z } = camera.to_camera(vector);
        let [across, up, depth] = [x * p[0] + z * p[8], y * p[5] + z * p[9], -z];
        [((across + depth) * width) / 2.0, ((depth - up) * height) / 2.0, 0.0, depth]
    };
    let (u, v, origin) = (see(*right), see(*down), see(*corner - camera.world.position()));
    let depth = origin[3];
    let columns = [u, v, [0.0, 0.0, depth, 0.0], origin];
    std::array::from_fn(|i| columns[i / 4][i % 4] / depth)
}
