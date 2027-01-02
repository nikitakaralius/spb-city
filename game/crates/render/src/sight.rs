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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{Camera, Lens};
    use crate::meshes::Blocks;
    use crate::mirror::cut_by_water;
    use crate::scene::cull_blocks;
    use gpu::scene::Geometry;
    use serde_json::Value;
    use shared::digest::{Dice, Digest};
    use shared::math::Vec3;

    fn random_camera(dice: &mut Dice) -> Camera {
        let lens = Lens::Perspective { fov: dice.between(30., 90.), aspect: dice.between(0.5, 2.2) };
        let mut camera = Camera::new(lens, dice.between(0.12, 8.), 14000.);
        camera.position = Vec3::new(dice.between(-3000., 3000.), dice.between(-20., 60.), dice.between(-3000., 3000.));
        camera.set_angles([dice.between(-1.4, 1.4), dice.between(-7., 7.), dice.between(-0.3, 0.3)]);
        camera.update();
        camera
    }

    #[test]
    fn sides_random_cameras_keep_same_things_as_old_game() {
        // Arrange
        let reference: Value = serde_json::from_str(include_str!("../tests/frame.json")).unwrap();
        let (mut dice, mut print) = (Dice::new(15), Digest::new());

        // Act
        for _ in 0..400 {
            let camera = random_camera(&mut dice);
            let cut = cut_by_water(&camera.projection, &camera.world, &camera.world_inverse, -2.2);
            let sides = Sides::new(&cut.unwrap_or_else(|| camera.to_screen()), cut.is_some());
            for _ in 0..30 {
                let mut around = || dice.between(-300., 300.);
                let [x, y, z] = [camera.position.x + around(), around() / 8., camera.position.z + around()];
                let (width, height) = (dice.between(0., 80.), dice.between(0., 60.));
                let answers = [
                    sides.see_sphere(&Sphere { center: Vec3::new(x, y, z), radius: width }),
                    sides.touch([x, x + width, y, y + height, z, z + width], 1.),
                    sides.see_block([x, y, z, height], width),
                ];
                print.numbers(&answers.map(u8::from));
            }
            let mut blocks = Blocks {
                center: [camera.position.x + dice.between(-300., 300.), -camera.position.z + dice.between(-300., 300.)],
                top: dice.between(5., 60.),
                details: std::array::from_fn(|_| dice.below(3) as u8),
                starts: vec![0],
            };
            for at in 1..34 {
                blocks.starts.push(blocks.starts[at - 1] + dice.below(3) as usize * 30);
            }
            let mut geometry = Geometry::new();
            cull_blocks(&blocks, &sides, &mut geometry);
            let groups: Vec<u32> = geometry.groups.iter().flat_map(|group| [group.start as u32, group.count as u32]).collect();
            print.numbers(&groups);
        }

        // Assert
        assert_eq!(print.hex(), reference["sight"]);
    }
}
