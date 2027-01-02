use shared::js;
use shared::math::{Depth, Mat4};

/// Взгляд на сцену: всё, что рисованию нужно от камеры. Глубину проекции пишут как в WebGL, от -1 до 1.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub projection: Mat4,
    /// где стоит камера
    pub world: Mat4,
    pub world_inverse: Mat4,
    pub layers: u32,
}

impl Default for View {
    /// Камера проходов обработки: координаты вершин и есть место на экране.
    fn default() -> Self {
        Self::new(Mat4::IDENTITY, Mat4::IDENTITY)
    }
}

impl View {
    pub fn new(projection: Mat4, world: Mat4) -> Self {
        Self { projection, world, world_inverse: world.inverse(), layers: 1 }
    }

    /// fov: угол обзора по высоте, в градусах; aspect: ширина к высоте.
    pub fn perspective(fov: f64, aspect: f64, near: f64, far: f64, world: Mat4) -> Self {
        let top = near * js::tan(std::f64::consts::PI / 180. * 0.5 * fov);
        let height = 2. * top;
        let width = aspect * height;
        let left = -0.5 * width;
        Self::new(Mat4::perspective([left, left + width, top, top - height], near, far, Depth::Symmetric), world)
    }

    /// sides: левый, правый, верхний и нижний край.
    pub fn orthographic(sides: [f64; 4], near: f64, far: f64, world: Mat4) -> Self {
        Self::new(Mat4::orthographic(sides, near, far, Depth::Symmetric), world)
    }

    /// Из мира на экран.
    pub fn to_screen(&self) -> Mat4 {
        self.projection * self.world_inverse
    }
}
