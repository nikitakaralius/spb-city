use super::uniforms::{LAMPS, PostUniforms, set_slot};
use shared::js;
use shared::math::{Mat4, Vec3, Vec4};

const REACH: f64 = 150.;

/// Ближние фонари, чей свет виден в воздухе.
#[derive(Debug, Default)]
pub struct NearbyLamps {
    lamps: Vec<[f32; 3]>,
}

impl NearbyLamps {
    /// `lamps`: по пять чисел на фонарь, первые три это место в городе.
    pub fn set(&mut self, lamps: &[f32]) {
        self.lamps = lamps.as_chunks().0.iter().map(|&[x, y, height, _, _]| [x, height, -y]).collect();
    }

    /// Ближайшие фонари перед камерой: место и яркость.
    pub fn select(&self, eye_to_world: &Mat4) -> Vec<Vec4> {
        let (eye, back) = (eye_to_world.position(), eye_to_world.axis(2));
        let mut near: Vec<(Vec3, f64)> = self
            .lamps
            .iter()
            .filter_map(|lamp| {
                let place = Vec3::from(lamp.map(f64::from));
                let offset = place - eye;
                let squared = offset.length_squared();
                (squared <= REACH * REACH && -offset.dot(back) >= -8.).then_some((place, squared))
            })
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let cutoff = if near.len() > LAMPS { near[LAMPS - 1].1.sqrt() } else { REACH };
        let light = |&(place, squared): &(Vec3, f64)| {
            let distance = squared.sqrt();
            place.extend(js::min(1., (cutoff - distance) / (cutoff * 0.3)) * js::min(1., distance / 14.))
        };
        near.iter().take(LAMPS).map(light).collect()
    }

    pub(super) fn load(&self, uniforms: &PostUniforms, eye_to_world: &Mat4) {
        let near = self.select(eye_to_world);
        uniforms.lamp_count.set(near.len() as f64);
        for (slot, lamp) in near.into_iter().enumerate() {
            set_slot(&uniforms.lamps, slot, lamp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamps_along_street(places: impl IntoIterator<Item = f32>) -> NearbyLamps {
        let mut lamps = NearbyLamps::default();
        lamps.set(&places.into_iter().flat_map(|y| [0., y, 5., 0., 0.]).collect::<Vec<f32>>());
        lamps
    }

    fn eye() -> Mat4 {
        Mat4::IDENTITY.with_position(Vec3::new(0., 5., 0.))
    }

    #[test]
    fn select_more_lamps_than_slots_keeps_nearest_and_fades_last() {
        // Arrange
        let lamps = lamps_along_street((0..40).map(|i| 10. + i as f32 * 3.));

        // Act
        let near = lamps.select(&eye());

        // Assert
        assert_eq!(near.len(), 32);
        assert_eq!(near[0], Vec4::new(0., 5., -10., 0.7142857142857143));
        assert_eq!(near[25], Vec4::new(0., 5., -85., 0.5825242718446603));
        assert_eq!(near[31], Vec4::new(0., 5., -103., 0.));
    }

    #[test]
    fn select_lamps_behind_and_far_away_skips_them() {
        // Arrange
        let lamps = lamps_along_street([-20., 160., 70.]);

        // Act
        let near = lamps.select(&eye());

        // Assert
        assert_eq!(near, [Vec4::new(0., 5., -70., 1.)]);
    }
}
