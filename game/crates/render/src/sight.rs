use shared::math::{Depth, Frustum, Mat4, Sphere};

/// Шесть плоскостей обзора: внутри каждой `x·a + y·b + z·c + d` не меньше нуля.
#[derive(Clone, Copy, Debug)]
pub struct Sides(pub [[f64; 4]; 6]);

impl Sides {
    /// Плоскости из матрицы прохода. has_water_cut: низ отражения режет вода, дальней плоскости там нет.
    pub fn new(to_screen: &Mat4, has_water_cut: bool) -> Self {
        let planes = Frustum::from_matrix(to_screen, Depth::Symmetric).planes;
        let mut sides = planes.map(|plane| [plane.normal.x, plane.normal.y, plane.normal.z, plane.constant]);
        if has_water_cut {
            sides[4] = [0., 0., 0., 1.];
        }
        Self(sides)
    }

    pub fn see_sphere(&self, sphere: &Sphere) -> bool {
        let center = sphere.center;
        self.0.iter().all(|[a, b, c, d]| {
            let distance = a * center.x + b * center.y + c * center.z + d;
            distance >= -sphere.radius || distance.is_nan()
        })
    }

    /// Коробка: от и до по x, по высоте, по z. slack: запас по высоте в метрах.
    pub fn touch(&self, [min_x, max_x, min_y, max_y, min_z, max_z]: [f64; 6], slack: f64) -> bool {
        self.0.iter().all(|&[a, b, c, d]| {
            let x = if a > 0. { max_x } else { min_x };
            let y = if b > 0. { max_y + slack } else { min_y - slack };
            let z = if c > 0. { max_z } else { min_z };
            a * x + b * y + c * z + d >= 0.
        })
    }

    /// Квадрат на земле: середина x, середина по высоте, z и половина высоты.
    pub fn see_block(&self, [x, y, z, half_height]: [f64; 4], half_side: f64) -> bool {
        self.0.iter().all(|[a, b, c, d]| a * x + b * y + c * z + d + (a.abs() + c.abs()) * half_side + b.abs() * half_height >= 0.)
    }
}
