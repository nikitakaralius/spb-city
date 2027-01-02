use shared::js;
use shared::math::{Mat4, Vec3, Vec4};

/// Та же матрица, но вместо z она даёт z минус w: ноль на дальней границе. Вычитать это в шейдере поздно,
/// там от разницы уже ничего не остаётся.
pub fn from_farthest(view_projection: &Mat4) -> Mat4 {
    let mut turned = *view_projection;
    for column in turned.elements.chunks_mut(4) {
        column[2] -= column[3];
    }
    turned
}

/// Куда на экране попадает сама камера. Здесь большие числа сокращаются, поэтому считаем с двойной точностью,
/// а камеру берём ровно такой, какой её увидит шейдер.
pub fn eye_clip_of(view_projection: &Mat4, eye: Vec3) -> Vec4 {
    *view_projection * eye.map(js::fround).extend(1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::View;
    use shared::math::{Euler, EulerOrder, Quat};

    /// Складывает так же, как видеокарта: каждое число округлено до одинарной точности.
    fn on_gpu(rows: &[f64], offset: &[f64], clip: f64) -> f64 {
        let add = |sum: f32, (row, part): (&f64, &f64)| sum + *row as f32 * *part as f32;
        rows.iter().zip(offset).fold(clip as f32, add).into()
    }

    #[test]
    fn eye_clip_of_camera_kilometres_away_keeps_place_exact() {
        // Arrange
        let place = Vec3::new(6461.37, 1.71, -13482.53);
        let world = Mat4::compose(place, Quat::from(Euler::new(0.1, 0.7, 0., EulerOrder::XYZ)), Vec3::ONE);
        let view_projection = View::perspective(60., 16. / 9., 0.12, 14000., world).to_screen();
        let offset = Vec3::new(3.5, -1.5, -4.25);
        let exact = view_projection * (place.map(js::fround) + offset).extend(1.);

        // Act
        let clip = eye_clip_of(&view_projection, place);

        // Assert
        let e = view_projection.elements;
        let depth = on_gpu(&[e[2], e[6], e[10]], &offset.to_array(), clip.z);
        assert!((depth - exact.z).abs() < 2e-6);
    }

    #[test]
    fn from_farthest_walls_metres_apart_far_away_stay_distinct_on_gpu() {
        // Arrange
        let view = View::perspective(60., 16. / 9., 0.12, 14000., Mat4::IDENTITY);

        // Act
        let e = from_farthest(&view.projection).elements;

        // Assert
        let depth_at = |distance: f64| js::fround(on_gpu(&[e[10]], &[-distance], e[14]) / -distance);
        assert!(depth_at(3000.) > depth_at(3000.01));
        assert!(depth_at(14000.).abs() < 1e-9);
    }
}
