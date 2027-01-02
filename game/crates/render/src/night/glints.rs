use super::city_lights::CityLights;
use super::light_mesh::{LightScene, buffer_of, glowing, once, repeated};
use crate::scene::Scene;
use crate::water::wave_shader;
use gpu::scene::{Attribute, GeometryKey, NodeKey, Store, Uniforms};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::WATER_GLINT_VERT;
use gpu::shaders::engine::page::water::shaders::LAMP_GLINT_FRAG;
use shared::js;
use shared::math::{Vec2, length2};
use shared::shader_text::fill_slots;
use std::sync::LazyLock;

/// Столько дорожек рисует слабый телефон.
const WEAK_COUNT: usize = 1200;
const CORNERS: [f32; 12] = [-1., -1., 1., -1., 1., 1., -1., 1., -1., 0., 1., 0.];
const INDEX: [u16; 12] = [0, 1, 5, 0, 5, 4, 4, 5, 2, 4, 2, 3];

/// Дорожка качается на тех же волнах, что и вода.
static FRAGMENT: LazyLock<&str> =
    LazyLock::new(|| fill_slots(LAMP_GLINT_FRAG, &[("waves", wave_shader())]).expect("место для волн в шейдере есть").leak());

/// Фонари у воды.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct GlintSources {
    places: Vec<[f32; 2]>,
    looks: Vec<[u8; 4]>,
}

impl GlintSources {
    pub fn new(city: &CityLights) -> Self {
        let places = city.lamp_places.as_chunks().0;
        let looks = city.lamp_looks.as_chunks().0;
        let pick = |&lamp: &usize| (places[lamp], looks[lamp]);
        let (places, looks) = city.water_lamps.iter().map(pick).unzip();
        Self { places, looks }
    }

    /// Ближайшие: сначала все ближе 400 м, потом до 1300 м.
    fn nearest(&self, eye: Vec2) -> Self {
        let distance = |&[x, y]: &[f32; 2]| js::max((f64::from(x) - eye.x).abs(), (f64::from(y) + eye.y).abs());
        let ring = |from: f64, to: f64| self.places.iter().zip(&self.looks).filter(move |(place, _)| (from..to).contains(&distance(place)));
        let (places, looks) = ring(0., 400.).chain(ring(400., 1300.)).take(WEAK_COUNT).unzip();
        Self { places, looks }
    }
}

/// Дорожки фонарей на воде.
#[derive(Debug)]
pub(super) struct WaterGlints {
    all: NodeKey,
    weak: Option<WeakGlints>,
}

/// На слабом телефоне: только ближайшие.
#[derive(Debug)]
struct WeakGlints {
    node: NodeKey,
    geometry: GeometryKey,
    sources: GlintSources,
    center: Vec2,
}

impl WaterGlints {
    pub fn new(scene: &mut Scene, lights: &mut LightScene, sources: GlintSources) -> Self {
        let whole = repeated(&CORNERS, 2, INDEX.to_vec())
            .with("aP", once(Attribute::instances(sources.places.concat(), 2)))
            .with("aL", once(Attribute::instances(sources.looks.concat(), 4)).normalized());
        let material = scene.create_material((WATER_GLINT_VERT, *FRAGMENT), &Uniforms::new(), &glowing());
        let whole = scene.store.add_geometry(whole);
        let all = lights.add_mesh(scene, whole, material, 3.);
        let weak = scene.graphics.device.is_mobile.then(|| {
            let mut part = repeated(&CORNERS, 2, INDEX.to_vec())
                .with("aP", Attribute::instances(vec![0f32; WEAK_COUNT * 2], 2))
                .with("aL", Attribute::instances(vec![0u8; WEAK_COUNT * 4], 4).normalized());
            part.instances = Some(0);
            let geometry = scene.store.add_geometry(part);
            let node = lights.add_mesh(scene, geometry, material, 3.);
            WeakGlints { node, geometry, sources, center: Vec2::new(1e9, 0.) }
        });
        Self { all, weak }
    }

    pub fn step(&mut self, store: &mut Store, eye: Vec2, is_weak: bool) {
        let Some(weak) = &mut self.weak else { return };
        store[self.all].is_visible = !is_weak;
        store[weak.node].is_visible = is_weak;
        if !is_weak || length2(eye.x - weak.center.x, eye.y - weak.center.y) <= 150. {
            return;
        }
        weak.center = eye;
        let near = weak.sources.nearest(eye);
        buffer_of(store, weak.geometry, "aP").write(0, &near.places.concat());
        buffer_of(store, weak.geometry, "aL").write(0, &near.looks.concat());
        store[weak.geometry].instances = Some(near.places.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_takes_close_ring_first_and_skips_far() {
        // Arrange
        let sources = GlintSources {
            places: vec![[900., 0.], [100., 0.], [0., 1300.], [399., -50.], [400., 0.]],
            looks: (0..5).map(|i| [i, 0, 0, 0]).collect(),
        };

        // Act
        let near = sources.nearest(Vec2::ZERO);

        // Assert
        assert_eq!(near.looks.iter().map(|look| look[0]).collect::<Vec<_>>(), [1, 3, 0, 4]);
    }
}
