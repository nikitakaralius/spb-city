use super::light_mesh::{add_hidden, glowing, repeated};
use crate::scene::Scene;
use gpu::scene::{Attribute, Node, NodeKey, Store, Uniforms};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::{SEARCHLIGHT_FRAG, SEARCHLIGHT_VERT};
use shared::math::{Vec2, length2};

/// Место на карте и высота. Последний это маяк в парке 300-летия.
const SPOTS: [[f64; 3]; 8] = [
    [-560., 560., 4.],
    [-505., 640., 4.],
    [-150., 985., 4.],
    [60., 1010., 4.],
    [-265., 215., 4.],
    [75., 428., 4.],
    [-820., 150., 4.],
    [-6414.2, 4732.5, 20.6],
];

/// Лучи прожекторов в небо.
#[derive(Debug)]
pub(super) struct Searchlights {
    node: NodeKey,
}

impl Searchlights {
    pub fn new(scene: &mut Scene) -> Self {
        let corners = [-1., 0., 0., 1., 0., 0., 1., 0.25, 0., -1., 0.25, 0., 1., 1., 0., -1., 1., 0.];
        let place = |(i, [x, y, height]): (usize, [f64; 3])| [x, height, -y, i as f64].map(|number| number as f32);
        let places: Vec<f32> = SPOTS.into_iter().enumerate().flat_map(place).collect();
        let beams = repeated(&corners, 3, vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5]).with("iP", Attribute::instances(places, 4));
        let beams = scene.store.add_geometry(beams);
        let uniforms = Uniforms::new().with("uBm", 0.);
        let material = scene.create_material((SEARCHLIGHT_VERT, SEARCHLIGHT_FRAG), &uniforms, &glowing());
        Self { node: add_hidden(scene, Node::mesh(beams, material), 4.) }
    }

    /// Без праздника на Неве светит один маяк, и тот виден только ночью и неподалёку.
    pub fn show(&self, store: &mut Store, eye: Vec2, night: f64) {
        store[self.node].is_visible = night > 0.3 && length2(eye.x + 6414., eye.y - 4732.) < 4500.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::Device;
    use crate::quality::{Care, Graphics};
    use crate::settings::{GraphicsSettings, SettingsHome};
    use crate::shared_uniforms::SharedUniforms;

    #[test]
    fn show_beacon_is_seen_only_at_night_and_nearby() {
        // Arrange
        let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
        let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2);
        let mut scene = Scene::new(SharedUniforms::default(), graphics, None);
        let beams = Searchlights::new(&mut scene);
        let (park, centre) = (Vec2::new(-6000., 4500.), Vec2::new(0., 0.));

        // Act
        let seen = [(park, 1.), (park, 0.), (centre, 1.)].map(|(eye, night)| {
            beams.show(&mut scene.store, eye, night);
            scene.store[beams.node].is_visible
        });

        // Assert
        assert_eq!(seen, [true, false, false]);
    }
}
